//! Native desktop room invites. Start the bridge only on a focused explicit
//! copy/paste shortcut. Never poll system contents or connect on a paste.
//! One serial worker owns the clipboard for X11 and keeps OS waits off Update.
use crate::game::Screen;
use accelerated::network::Invite;
use bevy::prelude::*;
use std::sync::{
    Mutex,
    mpsc::{self, Receiver, SyncSender, TryRecvError},
};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Op {
    Copy,
    Paste,
}

fn shortcut(
    screen: Screen,
    hosting: bool,
    focused: bool,
    keys: &ButtonInput<KeyCode>,
) -> Option<Op> {
    let chord = keys.any_pressed([KeyCode::ControlLeft, KeyCode::ControlRight])
        || (cfg!(target_os = "macos")
            && keys.any_pressed([KeyCode::SuperLeft, KeyCode::SuperRight]));
    if !chord || !focused {
        return None;
    }
    match screen {
        Screen::Room | Screen::Paused if hosting && keys.just_pressed(KeyCode::KeyC) => {
            Some(Op::Copy)
        }
        Screen::Join if !hosting && keys.just_pressed(KeyCode::KeyV) => Some(Op::Paste),
        _ => None,
    }
}
enum ResultText {
    Copied,
    Invite(String),
    Failed(&'static str),
}
fn validate_paste(raw: &str) -> ResultText {
    // No URLs, credentials, unrelated prose or clipboard fragments reach
    // game chat, visible fields or logs. Accept only a full numeric invite.
    if raw.len() <= 128
        && let Ok(inv) = raw.parse::<Invite>()
    {
        return ResultText::Invite(inv.as_text());
    }
    ResultText::Failed("Paste one invite: IP:port#roomcode.")
}
const UNAVAILABLE: &str = "Clipboard unavailable. Enter the invite manually.";
#[derive(Default)]
pub struct Bridge {
    bridge: Option<Worker>,
    pending: Option<Op>,
    ignore: bool,
}
struct Worker {
    send: SyncSender<Option<String>>,
    result: Mutex<Receiver<ResultText>>,
}
impl Worker {
    fn start() -> Option<Self> {
        let (send, recv) = mpsc::sync_channel::<Option<String>>(1);
        let (done, result) = mpsc::sync_channel(1);
        std::thread::Builder::new()
            .name("invite clipboard".into())
            .spawn(move || {
                let mut device = None;
                while let Ok(request) = recv.recv() {
                    if device.is_none() {
                        device = arboard::Clipboard::new().ok();
                    }
                    let result = match (device.as_mut(), request) {
                        (Some(b), Some(invite)) => match b.set_text(invite) {
                            Ok(()) => ResultText::Copied,
                            Err(_) => {
                                ResultText::Failed("Copy failed. Use the invite shown above.")
                            }
                        },
                        (Some(b), None) => match b.get_text() {
                            Ok(raw) => validate_paste(&raw),
                            Err(_) => ResultText::Failed("No text invite found. Type it instead."),
                        },
                        _ => ResultText::Failed(UNAVAILABLE),
                    };
                    if done.send(result).is_err() {
                        break;
                    }
                }
            })
            .ok()?;
        Some(Self {
            send,
            result: Mutex::new(result),
        })
    }
}
#[derive(Default)]
pub struct Consumed {
    pub typing: bool,
    pub accept: bool,
}
impl Bridge {
    fn request(&mut self, op: Op, room: &str) -> Result<(), &'static str> {
        if self.pending.is_some() {
            return Err("Waiting for the clipboard.");
        }
        let payload = match op {
            Op::Copy => Some(
                room.parse::<Invite>()
                    .map_err(|_| "No room invite available.")?
                    .as_text(),
            ),
            Op::Paste => None,
        };
        if self.bridge.is_none() {
            self.bridge = Worker::start();
        }
        let worker = self.bridge.as_ref().ok_or(UNAVAILABLE)?;
        worker.send.try_send(payload).map_err(|_| UNAVAILABLE)?;
        self.pending = Some(op);
        self.ignore = false;
        Ok(())
    }
    fn poll(&mut self) -> Option<ResultText> {
        self.pending?;
        let incoming = self.bridge.as_mut()?.result.get_mut().ok()?.try_recv();
        let result = match incoming {
            Ok(r) => r,
            Err(TryRecvError::Empty) => return None,
            Err(TryRecvError::Disconnected) => {
                self.bridge = None;
                ResultText::Failed(UNAVAILABLE)
            }
        };
        self.pending = None;
        (!self.ignore).then_some(result)
    }
    pub fn cancel(&mut self) {
        self.ignore = true;
    }
    // A handled shortcut consumes typed characters and Enter for this frame.
    // No reply is ever interpreted as user input.
    pub fn update(
        &mut self,
        s: &mut crate::game::Session,
        keys: &ButtonInput<KeyCode>,
        focused: bool,
    ) -> Consumed {
        let hosting = s.server.is_some();
        let pending = self.pending;
        let screen = s.screen;
        if !focused
            || match pending {
                Some(Op::Copy) => !hosting || !matches!(screen, Screen::Room | Screen::Paused),
                Some(Op::Paste) => hosting || screen != Screen::Join,
                None => false,
            }
        {
            if pending.is_some()
                && !self.ignore
                && !focused
                && matches!(screen, Screen::Room | Screen::Paused | Screen::Join)
            {
                s.status.clear();
            }
            self.cancel();
        }
        let reply = self.poll();
        let mut handled = Consumed {
            typing: false,
            accept: reply.is_some(),
        };
        if let Some(result) = reply {
            s.status = match result {
                ResultText::Copied => "Invite copied. Share it privately.".into(),
                ResultText::Invite(inv) => {
                    s.room = inv;
                    "Invite pasted. Enter to connect.".into()
                }
                ResultText::Failed(msg) => msg.into(),
            };
        }
        if let Some(op) = shortcut(screen, hosting, focused, keys) {
            handled = Consumed {
                typing: true,
                accept: true,
            };
            s.status = match self.request(op, &s.room) {
                Ok(()) => {
                    if op == Op::Paste {
                        "Checking invite…".into()
                    } else {
                        "Copying invite…".into()
                    }
                }
                Err(msg) => msg.into(),
            };
        }
        handled
    }
    pub fn reading(&self) -> bool {
        self.pending == Some(Op::Paste) && !self.ignore
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    const SAMPLE: &str = "127.0.0.1:38130#23456789abcdefgh";
    #[test]
    fn native_shortcuts_require_focus_the_right_screen_and_an_explicit_chord() {
        let mut k = ButtonInput::default();
        k.press(KeyCode::KeyV);
        assert_eq!(shortcut(Screen::Join, false, true, &k), None);
        k.press(KeyCode::ControlLeft);
        assert_eq!(shortcut(Screen::Join, false, true, &k), Some(Op::Paste));
        assert_eq!(shortcut(Screen::Join, false, false, &k), None);
        for screen in [Screen::Room, Screen::Playing, Screen::Paused, Screen::Menu] {
            assert_eq!(shortcut(screen, false, true, &k), None);
        }
        k.reset_all();
        k.press(KeyCode::ControlRight);
        k.press(KeyCode::KeyC);
        for screen in [Screen::Room, Screen::Paused] {
            assert_eq!(shortcut(screen, true, true, &k), Some(Op::Copy));
            assert_eq!(shortcut(screen, false, true, &k), None);
            assert_eq!(shortcut(screen, true, false, &k), None);
        }
        assert_eq!(shortcut(Screen::Playing, true, true, &k), None);
    }
    #[test]
    fn clipboard_text_cannot_supply_commands_or_extra_fields() {
        for raw in [
            "",
            "unrelated words",
            "https://test.invalid/not-a-room",
            &"x".repeat(129),
            &format!("{SAMPLE}\n{SAMPLE}"),
            &format!("{SAMPLE} arbitrary text"),
            "0.0.0.0:38130#23456789abcdefgh",
        ] {
            assert!(matches!(validate_paste(raw), ResultText::Failed(_)));
        }
        for raw in [SAMPLE, " 127.0.0.1/23456789ABCDEFGH\n"] {
            assert!(matches!(validate_paste(raw),ResultText::Invite(s) if s==SAMPLE));
        }
        assert!(matches!(
            validate_paste("[::1]:38130#23456789abcdefgh"),
            ResultText::Invite(_)
        ));
    }
    #[test]
    fn delayed_paste_is_discarded_after_edits() {
        let (send, _rx) = mpsc::sync_channel(1);
        let (tx, result) = mpsc::sync_channel(1);
        let mut bridge = Bridge {
            bridge: Some(Worker {
                send,
                result: Mutex::new(result),
            }),
            pending: Some(Op::Paste),
            ignore: false,
        };
        bridge.cancel();
        tx.send(ResultText::Invite(SAMPLE.to_owned())).ok().unwrap();
        assert!(bridge.poll().is_none());
        assert!(!bridge.reading());
        assert!(bridge.pending.is_none());
    }
    #[test]
    fn missing_clipboard_returns_control_to_manual_input() {
        let (send, _rx) = mpsc::sync_channel(1);
        let (tx, result) = mpsc::sync_channel(1);
        let mut bridge = Bridge {
            bridge: Some(Worker {
                send,
                result: Mutex::new(result),
            }),
            pending: Some(Op::Paste),
            ignore: false,
        };
        drop(tx);
        assert!(matches!(
            bridge.poll(),
            Some(ResultText::Failed(UNAVAILABLE))
        ));
        assert!(!bridge.reading());
        assert!(bridge.bridge.is_none());
    }
    #[test]
    fn copy_rejects_arbitrary_text_before_opening_a_device() {
        let mut bridge = Bridge::default();
        assert!(bridge.request(Op::Copy, "not a room").is_err());
        assert!(bridge.bridge.is_none());
        assert!(bridge.pending.is_none());
    }
    #[cfg(target_os = "linux")]
    #[test]
    #[ignore = "requires an isolated Xvfb display and explicit opt in; writes synthetic text only"]
    fn isolated_synthetic_clipboard_roundtrip() {
        use std::time::{Duration, Instant};
        assert_eq!(
            std::env::var("ACCELERATED_ISOLATED_X11").as_deref(),
            Ok("yes")
        );
        assert!(std::env::var_os("WAYLAND_DISPLAY").is_none());
        let mut bridge = Bridge::default();
        let wait = |bridge: &mut Bridge| {
            let until = Instant::now() + Duration::from_secs(4);
            loop {
                if let Some(reply) = bridge.poll() {
                    return reply;
                }
                assert!(Instant::now() < until);
                std::thread::yield_now();
            }
        };
        bridge.request(Op::Copy, SAMPLE).unwrap();
        assert!(matches!(wait(&mut bridge), ResultText::Copied));
        bridge.request(Op::Paste, "").unwrap();
        assert!(matches!(wait(&mut bridge),ResultText::Invite(s) if s==SAMPLE));
    }
}
