use accelerated::{
    format::{Course, Teams},
    network::{Client, Invite, Server},
    sim::{DT, Match, Mode},
};
use std::{
    env, io,
    process::ExitCode,
    sync::atomic::AtomicBool,
    thread,
    time::{Duration, Instant},
};
#[cfg(feature = "desktop")]
mod client;
#[cfg(feature = "desktop")]
pub(crate) use client::*;
mod options;
use options::Options;

const HELP: &str = "Accelerated // Orbitbreak

  accelerated                           Start the game menu
  accelerated --host                    Host a room and play on it
  accelerated --join IP:PORT#CODE        Join a friend's room
  accelerated --server                  Run a headless room
  accelerated --bot IP:PORT#CODE        Join as a headless test player
  accelerated --simulate                Run a bot match, without graphics
  accelerated --demo                    Watch a live local game
  accelerated --capture PATH.png        Render a single local demo frame and exit

Options:
  --team-size N                          1 to 64 per side (default: 3)
  --court standard|fusebox|ravel|perihelion|siltglass|lantern-cut|bell-throat  Select a court
  --touch                                Preview offline touch controls in landscape
  --venue floodwall|stadium                Select local venue artwork
  --mode break|relay|slip|circuit|convoy|free          Free Run is solo only
  --bind IP:PORT                         Default 0.0.0.0:38130 for --host and --server
  --seconds N                            Limit --bot or --simulate duration
  --view play|crossing|breach|critical|recovery|arena|sky|kit|frame|pulse|swing|cadence|cadence-wide|stride|stride-sequence|motor|motor-sequence|portrait|lineup|menu|join|wardrobe|nocturne             Set the capture view
  --frame N                              Show ride 1 through 10 in a Freight Relay capture
  --tick N                               Advance a capture to simulation tick N";
impl Options {
    fn parse() -> Result<Self, String> {
        let mut opt = Self::default();
        let mut course = Course::Standard;
        let mut explicit_size = false;
        let mut explicit_mode = false;
        let mut it = env::args().skip(1);
        while let Some(a) = it.next() {
            let mut arg = || {
                it.next()
                    .ok_or_else(|| format!("Expected a value after {a}"))
            };
            match a.as_str() {
                "--mode" => {
                    explicit_mode = true;
                    opt.mode = match arg()?.as_str() {
                        "break" => Mode::Break,
                        "relay" => Mode::Relay,
                        "slip" => Mode::Slipstream,
                        "convoy" => Mode::Convoy,
                        "circuit" => Mode::Circuit,
                        "free" => Mode::Practice,
                        _ => {
                            return Err(
                                "Unknown mode. Choose break, relay, slip, circuit, convoy, or free.".into(),
                            );
                        }
                    }
                }
                "--court" => {
                    course = match arg()?.as_str() {
                        "standard" => Course::Standard,
                        "fusebox" => Course::Fusebox,
                        "ravel" => Course::Ravel,
                        "perihelion" => Course::Perihelion,
                        "bell-throat" => Course::BellThroat,
                        "lantern-cut" => Course::LanternCut,
                        "siltglass" => Course::Siltglass,
                        _ => {
                            return Err(
                                "Choose standard, fusebox, ravel, perihelion, siltglass, lantern-cut or bell-throat for --court.".into(),
                            );
                        }
                    }
                }
                "--team-size" => {
                    explicit_size = true;
                    opt.teams = arg()?
                        .parse()
                        .ok()
                        .and_then(Teams::new)
                        .ok_or("Choose 1 to 64 players per team.")?
                }
                "--touch" => opt.touch = true,
                "--venue" => {
                    opt.stadium = match arg()?.as_str() {
                        "floodwall" => false,
                        "stadium" => true,
                        _ => return Err("Choose floodwall or stadium".into()),
                    }
                }
                "--host" => opt.host = true,
                "--server" => opt.headless = true,
                "--bind" => {
                    opt.bind = Some(
                        arg()?
                            .parse()
                            .map_err(|_| "Expected IP:port after --bind")?,
                    )
                }
                "--join" | "--bot" => {
                    opt.join = Some(arg()?.parse()?);
                    opt.bot = a == "--bot";
                }
                "--simulate" => opt.sim = true,
                "--seconds" => {
                    opt.seconds = Some(
                        arg()?
                            .parse::<u32>()
                            .map_err(|_| "Invalid seconds")?
                            .clamp(1, 3600),
                    )
                }
                "--demo" => opt.demo = true,
                "--frame" => {
                    opt.frame = Some(
                        arg()?
                            .parse::<u8>()
                            .ok()
                            .filter(|n| (1..=10).contains(n))
                            .ok_or("Choose a Freight Relay frame from 1 to 10.")?
                            - 1,
                    );
                }
                "--tick" => {
                    opt.tick = Some(
                        arg()?
                            .parse::<u32>()
                            .map_err(|_| "Invalid tick")?
                            .min(72000),
                    )
                }
                "--capture" => opt.capture = Some(arg()?),
                "--view" => {
                    opt.view = arg()?;
                    if !matches!(
                        opt.view.as_str(),
                        "play"
                            | "crossing"
                            | "breach"
                            | "critical"
                            | "recovery"
                            | "arena"
                            | "sky"
                            | "kit"
                            | "pulse"
                            | "swing"
                            | "cadence"
                            | "cadence-wide"
                            | "stride"
                            | "stride-sequence"
                            | "motor"
                            | "motor-sequence"
                            | "frame"
                            | "portrait"
                            | "lineup"
                            | "menu"
                            | "join"
                            | "wardrobe"
                            | "nocturne"
                            | "field-nocturne"
                            | "field-shear"
                            | "field-chorus"
                            | "field-glint"
                            | "field-aureole"
                    ) {
                        return Err("Unknown capture view".into());
                    }
                }
                _ => return Err(format!("Unknown option {a}; see --help.")),
            }
        }
        if opt.view == "join" && (opt.capture.is_none() || opt.touch) {
            return Err("Join view requires a desktop --capture.".into());
        }
        if matches!(opt.view.as_str(), "stride" | "stride-sequence") && opt.capture.is_none() {
            return Err("Stride studies require --capture.".into());
        }
        if opt.view.starts_with("field-")
            && (opt.capture.is_none() || !matches!(opt.mode, Mode::Circuit | Mode::Practice))
        {
            return Err(
                "Field previews require --capture and --mode circuit or --mode free.".into(),
            );
        }
        if [
            opt.host,
            opt.headless,
            opt.join.is_some(),
            opt.sim,
            opt.demo || opt.capture.is_some(),
        ]
        .iter()
        .filter(|b| **b)
        .count()
            > 1
        {
            return Err("Choose just one of host, join, server, bot, demo, or simulate.".into());
        }
        if !explicit_mode
            && matches!(
                course,
                Course::Perihelion | Course::LanternCut | Course::BellThroat
            )
        {
            opt.mode = Mode::Relay;
        } else if !explicit_mode && course == Course::Siltglass {
            opt.mode = Mode::Slipstream;
        }
        if opt.touch && (opt.host || opt.join.is_some() || opt.headless || opt.sim || opt.bot) {
            return Err("Touch preview is for offline graphical sessions only.".into());
        }
        if matches!(opt.view.as_str(), "motor" | "motor-sequence")
            && (opt.mode != Mode::Convoy || opt.capture.is_none() || course != Course::Standard)
        {
            return Err(
                "Motor studies require --capture and --mode convoy on the standard court.".into(),
            );
        }
        if opt.frame.is_some() && (opt.mode != Mode::Convoy || opt.capture.is_none()) {
            return Err("--frame applies only to --mode convoy --capture.".to_owned());
        }
        if course != Course::Standard {
            if opt.join.is_some() {
                return Err("The host selects the court. Omit --court when joining.".into());
            }
            if !course.allows(opt.mode) {
                return Err(format!("{course:?} does not support {}.", opt.mode.title()));
            }
            if !explicit_size {
                opt.teams = Teams::new(match course {
                    Course::Ravel => 4,
                    Course::Perihelion => 32,
                    Course::Siltglass => 3,
                    Course::LanternCut => 8,
                    Course::BellThroat => 16,
                    _ => 2,
                })
                .unwrap();
            }
            opt.teams = opt
                .teams
                .on(course)
                .ok_or("Team sizes: Fusebox 1-2, Ravel 4-8, Perihelion 32-64, Siltglass 2-4, Lantern Cut 6-12, Bell Throat 12-24.")?;
        }
        Ok(opt)
    }
}
fn main() -> ExitCode {
    if cfg!(any(target_arch = "wasm32", target_os = "ios")) {
        // A device host or browser starts on Dispatch, with no CLI arguments.
        return match run(Options::default()) {
            Ok(()) => ExitCode::SUCCESS,
            Err(_) => ExitCode::FAILURE,
        };
    }
    if env::args().any(|s| s == "--help" || s == "-h") {
        println!("{HELP}");
        return ExitCode::SUCCESS;
    }
    match Options::parse().and_then(|options| run(options).map_err(|e| e.to_string())) {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("Accelerated: {e}");
            ExitCode::FAILURE
        }
    }
}
fn run(options: Options) -> io::Result<()> {
    if options.headless {
        let server = Server::with_teams(options.address(), options.mode, options.teams)?;
        println!(
            "{}  |  120 Hz  |  {} slots",
            options.mode.title(),
            options.teams.slots()
        );
        println!("Join: {}", server.invite().advertised().as_text());
        println!("Share only with your group. Press Ctrl+C to stop.");
        return server.run(&AtomicBool::new(false));
    }
    if options.bot {
        let invite = options.join.as_ref().expect("bot requires invite");
        return bot(invite, options.seconds.unwrap_or(15));
    }
    if options.sim {
        let mut g = Match::with_teams(options.mode, options.teams);
        let start = Instant::now();
        for _ in 0..(options.seconds.unwrap_or(120) * 120) {
            g.tick_play(None);
            if g.winner.is_some() {
                break;
            }
        }
        let tags: u32 = g.stats.iter().map(|x| x.tags as u32).sum();
        let breaks: u32 = g.stats.iter().map(|x| x.changes as u32).sum();
        println!(
            "{} seats={} ticks={} score={}:{} tags={} fractures={} elapsed_ms={}",
            g.mode.title(),
            g.count(),
            g.tick,
            g.score[0],
            g.score[1],
            tags,
            breaks,
            start.elapsed().as_millis()
        );
        return Ok(());
    }
    #[cfg(feature = "desktop")]
    {
        game::run(options)
    }
    #[cfg(not(feature = "desktop"))]
    {
        Err(io::Error::other(
            "Desktop disabled. Use --server, --simulate, or --bot.",
        ))
    }
}

fn bot(invite: &Invite, seconds: u32) -> io::Result<()> {
    let mut g = Match::new(Mode::Break);
    let mut client = Client::connect(invite)?;
    let start = Instant::now();
    let mut samples = Vec::new();
    let dt = Duration::from_secs_f32(DT);
    let mut next = start;
    while start.elapsed() < Duration::from_secs(seconds as u64) {
        let before = client.snapshots;
        client.poll(&mut g)?;
        if client.timed_out() {
            return Err(io::Error::new(io::ErrorKind::TimedOut, "No room response"));
        }
        if client.snapshots > before {
            samples.push(client.rtt_ms);
        }
        let input = client.slot.map(|i| g.autopilot(i)).unwrap_or_default();
        client.step(&mut g, input)?;
        next += dt;
        if next > Instant::now() {
            thread::sleep(next.saturating_duration_since(Instant::now()));
        }
    }
    let slot = client
        .slot
        .ok_or_else(|| io::Error::other("No snapshots received"))?;
    samples.sort_by(f32::total_cmp);
    println!(
        "slot={} peers={} acknowledged={} snapshots={} gaps={} smoothed_echo_median_ms={:.1} smoothed_echo_p95_ms={:.1} max_correction_m={:.3} score={}:{}",
        slot,
        client.peers.count_ones(),
        client.ack,
        client.snapshots,
        client.missing,
        samples[samples.len() / 2],
        samples[samples.len() * 95 / 100],
        client.max_correction,
        g.score[0],
        g.score[1]
    );
    Ok(())
}
