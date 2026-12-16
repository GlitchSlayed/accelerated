//! Real localhost UDP. This test introduces simulated queue delay, loss, jitter,
//! duplicates and reordering on the path to and from a second participant.
use accelerated::{
    network::{Client, Invite, Server},
    sim::{Input, Match, Mode, gate},
};
use bevy::prelude::*;
use std::net::{SocketAddr, UdpSocket};

fn room() -> Server {
    Server::bind("127.0.0.1:0".parse().unwrap(), Mode::Slipstream).unwrap()
}
struct Link {
    socket: UdpSocket,
    target: SocketAddr,
    sender: Option<SocketAddr>,
    waiting: Vec<(usize, SocketAddr, Vec<u8>)>,
    packets: usize,
    drops: usize,
}
impl Link {
    fn new(target: SocketAddr) -> Self {
        let socket = UdpSocket::bind("127.0.0.1:0").unwrap();
        socket.set_nonblocking(true).unwrap();
        Self {
            socket,
            target,
            sender: None,
            waiting: Vec::new(),
            packets: 0,
            drops: 0,
        }
    }
    fn pump(&mut self, tick: usize) {
        let mut buf = [0; 1300];
        while let Ok((n, addr)) = self.socket.recv_from(&mut buf) {
            assert!(n <= 1200);
            let dest = if addr == self.target {
                self.sender.unwrap()
            } else {
                self.sender = Some(addr);
                self.target
            };
            self.packets += 1;
            if self.packets.is_multiple_of(17) {
                self.drops += 1;
                continue;
            }
            let due = tick + 3 + self.packets * 17 % 4;
            self.waiting.push((due, dest, buf[..n].to_vec()));
            if self.packets.is_multiple_of(23) {
                self.waiting.push((due + 5, dest, buf[..n].to_vec()));
            }
        }
        self.waiting.retain(|(due, addr, bytes)| {
            if *due <= tick {
                self.socket.send_to(bytes, addr).unwrap();
                false
            } else {
                true
            }
        });
    }
}
#[test]
fn two_real_clients_converge_after_loss_and_reordering() {
    let mut room = room();
    let mut link = Link::new(room.invite().address);
    let mut invite = room.invite();
    invite.address = link.socket.local_addr().unwrap();
    let mut a = Client::connect(&room.invite()).unwrap();
    let mut b = Client::connect(&invite).unwrap();
    let (mut ga, mut gb) = (Match::new(Mode::Break), Match::new(Mode::Break));
    let mut b_moved = false;
    for tick in 0..460 {
        let wish = if tick < 120 { Vec3::Z } else { Vec3::ZERO };
        let ia = Input {
            wish: -wish,
            aim: Vec3::NEG_Z,
            jump: tick == 53,
            ..Default::default()
        };
        let ib = Input {
            wish,
            aim: Vec3::Z,
            jump: tick == 54,
            dash: tick == 62,
            slide: tick > 110 && tick < 140,
            ..Default::default()
        };
        a.step(&mut ga, ia).unwrap();
        b.step(&mut gb, ib).unwrap();
        link.pump(tick);
        if tick == 180 {
            room.game
                .arena
                .fracture(Vec3::new(-15., -0.5, 15.), 0.5, 5., 0);
            let i = a.slot.unwrap();
            room.game.ball.holder = Some(i);
            room.game.runners[i].p = gate(0) - Vec3::Y;
            room.game.runners[i].v = Vec3::ZERO;
        }
        room.step().unwrap();
        link.pump(tick);
        a.poll(&mut ga).unwrap();
        b.poll(&mut gb).unwrap();
        if tick == 120 {
            b_moved = room.game.runners[1].p.z > -15.;
        }
        if tick == 230 {
            assert_eq!(ga.score, [1, 0]);
            assert_eq!(ga.score, gb.score);
            assert_eq!(ga.arena.broken, gb.arena.broken);
            assert!(gb.arena.broken > 0);
            assert_eq!(
                ga.arena
                    .tiles
                    .iter()
                    .map(|t| t.active())
                    .collect::<Vec<_>>(),
                gb.arena
                    .tiles
                    .iter()
                    .map(|t| t.active())
                    .collect::<Vec<_>>()
            );
        }
    }
    assert!(b_moved, "remote player did not move");
    assert_eq!((a.slot, b.slot), (Some(0), Some(1)));
    assert_eq!(ga.mode, Mode::Slipstream);
    assert_eq!(gb.mode, Mode::Slipstream);
    assert_eq!(room.players(), 2);
    assert!(a.ack >= 450 && b.ack >= 420);
    assert!(link.drops > 10 && b.snapshots > 85 && b.missing > 0);
    assert!(room.peak_datagram <= 1200);
    assert!(gb.runners.iter().all(|r| r.p.is_finite()));
    println!(
        "sim ticks=460, datagrams={}, dropped={}, snapshots=[{},{}], largest={} B, last input ack=[{},{}]",
        link.packets, link.drops, a.snapshots, b.snapshots, room.peak_datagram, a.ack, b.ack
    );
    drop(b);
    for t in 460..1080 {
        if t % 2 == 0 {
            a.step(&mut ga, Input::default()).unwrap();
        }
        link.pump(t);
        room.step().unwrap();
        a.poll(&mut ga).unwrap();
    }
    assert_eq!(room.players(), 1);
}
#[test]
fn invalid_invites_and_bad_mac_cannot_take_a_slot() {
    let mut server = room();
    assert!("0.0.0.0:38130#abc".parse::<Invite>().is_err());
    assert!("127.0.0.1".parse::<Invite>().is_err());
    let mut bad = server.invite();
    bad.code = "2222222222222222".into();
    let _rogue = Client::connect(&bad).unwrap();
    let socket = UdpSocket::bind("127.0.0.1:0").unwrap();
    for n in [1, 2, 12, 512, 1200, 1450] {
        socket.send_to(&vec![0; n], bad.address).unwrap();
    }
    for _ in 0..8 {
        server.step().unwrap();
    }
    assert_eq!(server.players(), 0);
}
#[test]
fn session_caps_at_six_slots_and_frees_departed_players() {
    let mut server = room();
    let mut participants: Vec<_> = (0..7)
        .map(|_| Client::connect(&server.invite()).unwrap())
        .collect();
    server.step().unwrap();
    assert_eq!(server.players(), 6);
    drop(participants.remove(1));
    server.step().unwrap();
    assert_eq!(server.players(), 5);
}

#[test]
fn a_listen_lobby_holds_the_round_until_its_host_launches() {
    use accelerated::network::ServerThread;
    use std::{
        thread,
        time::{Duration, Instant},
    };
    let host = ServerThread::lobby("127.0.0.1:0".parse().unwrap(), Mode::Relay).unwrap();
    let mut a = Client::connect(&host.invite).unwrap();
    let mut b = Client::connect(&host.invite).unwrap();
    let mut ga = Match::new(Mode::Break);
    let mut gb = Match::new(Mode::Break);
    let start = Instant::now();
    let mut launched = false;
    while start.elapsed() < Duration::from_secs(3) {
        a.step(&mut ga, Input::default()).unwrap();
        b.step(&mut gb, Input::default()).unwrap();
        a.poll(&mut ga).unwrap();
        b.poll(&mut gb).unwrap();
        if !launched && a.waiting && b.waiting && a.snapshots >= 3 && b.snapshots >= 3 {
            assert_eq!(ga.tick, 0);
            assert_eq!(gb.tick, 0);
            assert_eq!(a.peers.count_ones(), 2);
            host.launch();
            launched = true;
        }
        if launched && !a.waiting && !b.waiting && gb.tick > 2 {
            break;
        }
        thread::sleep(Duration::from_millis(8));
    }
    assert!(launched && !a.waiting && !b.waiting);
    assert!(ga.tick > 0 && gb.tick > 0);
}

#[test]
fn two_clients_receive_the_same_custom_appearance() {
    let mut room = room();
    let mut a = Client::connect(&room.invite()).unwrap();
    let mut b = Client::connect(&room.invite()).unwrap();
    a.suit.turn(1, 1);
    a.suit.turn(6, 2);
    a.suit.turn(8, 1);
    let mut g = Match::new(Mode::Break);
    for _ in 0..12 {
        a.step(&mut g, Input::default()).unwrap();
        room.step().unwrap();
        b.poll(&mut g).unwrap();
    }
    assert_eq!(room.game.kits[0], a.suit);
    assert_eq!(g.kits[0], a.suit);
}

#[test]
fn polling_between_physics_ticks_does_not_rewind_a_running_opponent() {
    let mut server = Server::with_teams(
        "127.0.0.1:0".parse().unwrap(),
        Mode::Break,
        accelerated::format::Teams::new(1).unwrap(),
    )
    .unwrap();
    let mut runner = Client::connect(&server.invite()).unwrap();
    let mut watcher = Client::connect(&server.invite()).unwrap();
    let mut own = Match::new(Mode::Break);
    let mut view = Match::new(Mode::Break);
    server.game.runners[0].p = Vec3::new(0., 0., 18.);
    let mut peak = 0f32;
    let mut rewind = 0f32;
    let mut turns = 0f32;
    for tick in 0..128 {
        runner
            .step(
                &mut own,
                Input {
                    wish: Vec3::NEG_Z,
                    aim: if tick < 60 { Vec3::NEG_Z } else { Vec3::Z },
                    ..default()
                },
            )
            .unwrap();
        let before = view.runners[0];
        watcher.step(&mut view, Input::default()).unwrap();
        let between = view.runners[0];
        server.step().unwrap();
        runner.poll(&mut own).unwrap();
        watcher.poll(&mut view).unwrap();
        let after = view.runners[0];
        if tick >= 34 {
            peak = peak.max(between.p.distance(after.p));
            rewind = rewind.max(between.p.z - before.p.z);
            turns = turns
                .max(between.aim.angle_between(after.aim))
                .max(before.aim.angle_between(between.aim));
            assert!(after.aim.is_normalized());
        }
    }
    assert_eq!(runner.slot, Some(0));
    assert_eq!(watcher.slot, Some(1));
    println!(
        "four-tick remote: network-only position step {peak:.4}, backward tick {rewind:.4}, turn {:.2} deg/tick",
        turns.to_degrees()
    );
    assert!(peak < 0.002 && rewind < 0.002 && turns.to_degrees() <= 46.);
    assert!(view.runners[0].p.z < 8.);
    assert!(view.runners[0].aim.z > 0.995);
}

#[test]
fn delayed_snapshots_do_not_freeze_a_runner_on_each_late_arrival() {
    let mut server = Server::with_teams(
        "127.0.0.1:0".parse().unwrap(),
        Mode::Break,
        accelerated::format::Teams::new(1).unwrap(),
    )
    .unwrap();
    let mut link = Link::new(server.invite().address);
    let mut invite = server.invite();
    invite.address = link.socket.local_addr().unwrap();
    let mut runner = Client::connect(&server.invite()).unwrap();
    let mut watcher = Client::connect(&invite).unwrap();
    let mut own = Match::new(Mode::Break);
    let mut view = Match::new(Mode::Break);
    server.game.runners[0].p = Vec3::new(0., 0., 18.);
    server.game.ball.pos = Vec3::new(0., 0.5, -8.);
    assert!(!server.game.field().outside(server.game.runners[0].p));
    let mut stagnant = 0;
    let mut peak = 0f32;
    let mut backward = 0f32;
    let mut count = 0;
    for tick in 0..196 {
        let prev = view.runners[0].p.z;
        runner
            .step(
                &mut own,
                Input {
                    wish: Vec3::NEG_Z,
                    aim: Vec3::NEG_Z,
                    ..default()
                },
            )
            .unwrap();
        watcher.step(&mut view, Input::default()).unwrap();
        link.pump(tick);
        server.step().unwrap();
        link.pump(tick);
        runner.poll(&mut own).unwrap();
        watcher.poll(&mut view).unwrap();
        if tick >= 44 {
            let d = prev - view.runners[0].p.z;
            stagnant += usize::from(d.abs() < 0.0005);
            peak = peak.max(d);
            backward = backward.max(-d);
            count += 1;
        }
    }
    assert_eq!((runner.slot, watcher.slot), (Some(0), Some(1)));
    println!(
        "jitter: static {stagnant}/{count}, peak {peak:.4}, backward {backward:.4}, missing {}, link drops {}",
        watcher.missing, link.drops
    );
    assert!(link.drops > 2 && watcher.missing > 1);
    assert!(stagnant <= 12 && backward < 0.001 && peak < 0.29);
}
