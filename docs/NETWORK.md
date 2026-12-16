# Orbitbreak room protocol

A room has two to 128 seats. Humans alternate between Tide and Ember. Unoccupied seats run the same input-driven movement code as humans. When a participant leaves or times out, the bot resumes that seat. The room ends when its listen host exits; there is no host migration.

## Why this architecture?

The shared Rust simulation is one bounded state object, not a collection of networked render entities. For Bevy 0.17.3, the upstream compatibility charts list [Lightyear 0.25](https://github.com/cBournhonesque/lightyear#supported-bevy-version), [bevy_renet 3.0](https://github.com/lucaspoffo/renet/blob/master/bevy_renet/README.md) and [Replicon 0.36–0.37](https://github.com/simgine/bevy_replicon#bevy-compatibility). Those are good candidates if the arena expands substantially. For this bounded court, a nonblocking UDP socket and a manually bounded binary format keep the client and headless server on one movement model, without a second replicated ECS.

- **Authority:** The host steps at 120 Hz. A peer can submit a validated cosmetic selection, movement direction, aim and button state, never a position, score, collision result or ownership change. At most one movement command is consumed per player per step. Missing frames reuse held movement briefly, never button edges.
- **Responsiveness:** The client moves immediately and retains unacknowledged inputs. After each authoritative snapshot it restores the local runner's position, velocity, wall normal, jump timers, slide chain, grapple and other movement state, then replays outstanding commands. Small visual corrections decay. Contacts, tackles, possession, scoring and arena damage remain authoritative. See [Gabriel Gambetta's prediction and reconciliation model](https://www.gabrielgambetta.com/client-side-prediction-server-reconciliation.html).
- **Packet loss:** Send recent input history, normally at 60 packets/second, with immediate sends on action edges. Repeated sequences are deduplicated. Remote motion interpolates over one nominal 30 Hz snapshot interval. [ORBC](#orbc-remote-motion) also addresses between-tick polling, late frames and large-room corrections. See Glenn Fiedler on [redundant input](https://gafferongames.com/post/state_synchronization/) and [snapshot interpolation](https://gafferongames.com/post/snapshot_interpolation/).
- **Recovery:** Each frame carries the full score, clock, an exact local movement state, a 128-bit human-seat mask, selected remote poses, core, phase charge, damage and reprint time for every tile. The next valid frame repairs stale topology without retransmitting old debris. Cosmetic fragments are simulated locally. Old snapshots are dropped. Messages are bounded at 1,200 bytes.
- **Rooms:** The room code is random per server instance. A [BLAKE3 keyed authenticator](https://docs.rs/blake3/latest/blake3/fn.keyed_hash.html) covers each datagram. A session nonce separates participants. This is **not encryption or a player identity service**: all invite holders share the room secret. Use a private network with trusted players. Do not post an active invite publicly.

## Verification

Run the direct two-peer test and the impaired-link test with:

```sh
cargo test --locked --no-default-features --test transport -- --nocapture
```

The appearance field is a 32-bit word with twelve two-bit selectors. The fourth value of each selector and the unused high bits are rejected. The host echoes validated outfits for all sampled players in each snapshot; a round-trip test checks the result on a second client. Selection never enters the physics code. Use the same build on every peer.

The transport tests use real loopback UDP sockets, not a mocked network interface. One test deliberately delays, drops, duplicates and reorders datagrams in simulation time. It checks score and tile agreement, input acknowledgements, bounded packet size and departure. Another holds two clients in a listen lobby until the host launches the round.

For a wall-clock smoke test, start a server bound to 127.0.0.1:0, copy the generated invite, and run the following from two other terminals. The bot reports snapshot gaps, smoothed command-echo timing and maximum movement correction. These are neither display latency nor an estimate of internet ping.

```sh
cargo run --locked --no-default-features -- --bot "IP:PORT#ROOMCODE" --seconds 15
```

## Large rooms

A six-seat full snapshot cannot just grow to 128 full runner states. Following the priorities in [state synchronization](https://gafferongames.com/post/state_synchronization/) and the loss tradeoffs of [packet fragmentation](https://gafferongames.com/post/packet_fragmentation_and_reassembly/), each client receives the following at 30 Hz:

- One complete local runner, including full-precision position and velocity for replay.
- Up to 15 compact remote records. With a full court, seven slots prioritize the carrier and nearest runners, and eight cycle through the roster. Every seat can be refreshed within 16 snapshots without packet loss. Remote samples contain absolute values rather than a delta against an unacknowledged baseline.
- In ORBC, optional ten-byte absolute movement corrections after the regular fields. Small rooms with a full record per seat do not pay for these.
- Full score, core, structural health and repair state, plus up to four cosmetic impact events. Unselected runners coast between updates. Far motion and scoreboard information can lag; an impact effect can be missed without losing its consequences.

Run the opt-in workload locally. There is no external target option.

```sh
cargo test --locked --profile preview --no-default-features --test scale -- --include-ignored --nocapture
```

**Initial ORB3 sample.** One Linux machine, preview profile, one process, 128 UDP clients on loopback, scripted motion, six seconds. All clients received 180 snapshots. The server completed 720 steps; p50 0.449 ms, p95 1.338 ms, p99 2.047 ms, maximum 25.335 ms. Two steps missed the 8.33 ms target. Downstream game payload averaged 204.4 kbit/s per client, excluding UDP/IP overhead. Peak observed datagram 893 bytes; a separate all-tether stress fixture reached 1,008 bytes. These are observations, not pass thresholds. No rendering, hardware controller, internet route or adversarial traffic was involved.

**What this does not establish:** smooth global multiplayer, 128 human clients over a WAN, or comfortable play on a particular GPU. The next network work is congestion feedback and adaptive pacing, especially for larger rooms. See [RFC 8085](https://www.rfc-editor.org/rfc/rfc8085) for the design constraints.

## Closed Circuit

The local client advances trigger rhythm, heat, focus and windup immediately, then replays unacknowledged commands from the host’s device state. The host checks the playlist, possession, protection, timing, line of sight, team and distance; peers send neither a target nor a damage amount. A hit confirmation counter distinguishes an ordinary shield contact from a tag or strip. Remote windups and up to four transient light trails travel with the same packet. The ORB4 all-tether, full-trace fixture reached 1,089 bytes. The older ORB3 observations above are retained for comparison and do not describe this layout.

**ORB5: two-layer vitality.** The host drains shield first, applies any remainder to health and owns reprints. Input replay may predict shield recovery but cannot grant health. Each snapshot adds one quantized 16-bit health value for the local player and one byte for each sampled remote. The all-tether, full-trace fixture now reaches 1,106 bytes under the 1,200-byte budget; this is a packet-size check, not a new latency benchmark. Mixed ORB4/ORB5 rooms are unsupported.

## Limits

No matchmaking service, account system, public-server hardening, encryption, automatic NAT traversal, sophisticated congestion control or server rewind for high-latency strikes. A two-machine internet trial remains necessary before making wide-area latency claims. The protocol version in the header must change when a wire layout changes.

**Pulse floor contact.** Use the same build on both ends. A trigger edge starts a 25-tick countdown. The owner predicts the animation and the timing of a self-vault. Unacknowledged commands replay from the server's countdown, not from a new input edge. The host resolves the impulse, possession and damage once, at the expiry tick, using the current arena and runner states. The original trigger-to-trigger cooldown starts on input. A tag, new possession or a round reset interrupts an unfinished slam.

The existing ORB5 windup, swing and burst fields carry the change without increasing the packet size. Between samples remote poses can advance visually; they never authorize contacts. Deck rings come only from received or locally authoritative bursts. A lost snapshot can delay a ring, and only the latest four bursts travel in each snapshot. A missing effect does not undo a host result.

## ORB6: Freight Relay

All peers must use the same version. In Freight Relay, each sampled seat adds two bytes: the frame and missing-module mask share one byte, and the second identifies the driver or the absence of a driver. Each passenger stows their original vehicle. The server owns boarding, swaps, module loss, service, relay charge and scores. Clients predict steering and replay unacknowledged drive inputs. Driver and passenger share an interest slot priority immediately behind the carrier. The independent rotating window still visits every seat. The stress fixture reached **1,138 bytes** in Freight Relay and **1,106 bytes** in Orbitbreak.

One Linux loopback sample used one process with 128 real UDP clients, scripted movement and a dedicated in-process server. Game code used optimization level 2 and dependencies used the dev profile. Over 720 steps in six seconds the server step measured 0.141 ms median, 1.170 ms p95, 1.729 ms p99 and 2.961 ms peak. All peers received 180 snapshots with zero reported gaps. Peak payload was 1,023 bytes and mean server payload per client was 225.2 kbit/s. **These are local server timings, not network latency or a WAN guarantee.** The separate route audit runs bots directly in the simulation and does not send any traffic.

```sh
cargo test --profile preview --locked --no-default-features --test scale freight_loopback -- --ignored --nocapture
cargo test --profile preview --locked --no-default-features --test convoy measure_freight_routes -- --ignored --nocapture
```

## ORB7: host-selected courses

A single extra byte identifies the physical court before any runner, tether or tile is decoded. Fusebox is accepted only for one or two per side in Orbitbreak and Closed Circuit. A host cannot select it in Freight Relay, and a client cannot override the host's court with a local art setting. Ravel uses course ID 2 for four to eight per side in Orbitbreak and Slipstream. Older ORB7 clients do not know this ID. Use the same game build throughout the room. All three layouts keep the 136-slot fracture table. Selecting a local venue only changes artwork. The Ravel course itself always uses the stadium. The maximum all-tether stress sample is now 1,107 bytes in Orbitbreak and 1,139 bytes in Freight Relay. Earlier ORB6 measurements above describe the earlier build.

On Fusebox and Ravel, the first seat to resolve simultaneous actions rotates after each score regardless of which team scored. Both teams get a mirrored bot launch cadence. Stale packets cannot start a new round or select a different court.


The eight Ravel ramps use locally reconstructed planes. The course and tile IDs determine their orientation and slope; no surface arrays are sent over the network. The simulation uses those planes for a runner’s footprint, slide jumps, grapple intersections and the rebound of a dropped core. A loopback test joins two clients, knocks out a ramp on the host and compares each client’s course, grade and missing tile.

## Freight contact

The server sweeps active drivers along X and resolves overlapping pairs in two passes. Hull corrections respect intact court surfaces. A passenger’s stowed frame has no collision proxy. A dismount looks for a free place beside the driver, then behind and ahead. When none is safe, the passenger remains aboard until space opens. Clients keep predicting steering and arena motion. They never award a local vehicle collision against an interpolated or stale peer. Velocity and position corrections travel in the existing server snapshot.

With driver contacts active, an ORB7 loopback run used 128 clients for 720 ticks in 6.000 seconds. All clients received 180 snapshots. The measured server step was 1.111 ms at p95 and 6.032 ms at maximum, with no steps over the 8.33 ms budget in this sample. Peak payload was 1,024 bytes; average server payload was 230.0 kbit/s per client. This single local run excludes rendering, IP overhead and wide-area transit. It is not a hosted-match guarantee.

## ORB8: Perihelion

All room participants must use the same build. Course ID `3` selects the port. Both host and decoder check for 32–64 players per team and a relay playlist. No additional meshes, control points or actor lists are sent. Clients reconstruct the eight inclines from the layout ID. Each charge ring sits 4.8 units higher while its corresponding slab is active; the existing slab state moves the visual ring, the objective marker, onboard service and the authoritative charge check together. Drops and repairs do not change other playlists.

### Route test

Use four full-roster bot conditions, each with six deterministic initial simulation tick offsets. Each game stops at a winner or 315 simulated seconds. Count the first lateral trench crossing per uninterrupted carry until the first 50 crossings in each condition. The score column sums all six games, even if the 50th crossing came earlier. An exit fails if it receives no traffic or more than 30 of those 50. Both teams must score at least once across the six games.

| Playlist | Team size | Negative Z exit | Center | Positive Z exit | Tide : Ember |
| --- | --- | ---: | ---: | ---: | ---: |
| Phase Relay | 32v32 | 20 | 15 | 15 | 7 : 3 |
| Phase Relay | 64v64 | 14 | 19 | 17 | 1 : 5 |
| Freight Relay | 32v32 | 15 | 22 | 13 | 3 : 4 |
| Freight Relay | 64v64 | 12 | 26 | 12 | 4 : 3 |

All four conditions used all three exits. Some games remained scoreless after the time cap. These are not human playtests and do not establish competitive balance. Bot steering uses ordinary inputs: a courier takes a transfer, exits around the outer shoulder and checks approaching vehicle traffic. Human movement, impact strength and scoring rules are unchanged.

### Network sample

A local 64v64 Freight Relay run on Perihelion used 128 clients for 720 ticks in 6.000 seconds. The server step was 1.058 ms at the 95th percentile and 2.710 ms at worst. The peak packet was 1,024 bytes. Every client received 180 snapshots with zero observed sequence gaps. Server payload averaged 228.2 kbit/s per peer, excluding transport overhead. This measures local simulation and packet handling, not internet latency, graphical frame rate or mobile performance.

To repeat the separate, opt-in tests from a checkout, finish the route run before timing loopback. Run the networking test on an otherwise idle machine. Both workloads are local.

```sh
cargo --config 'profile.dev.package.accelerated.opt-level = 2' test --locked --no-default-features --test port count_transfers -- --ignored --nocapture --test-threads=4
cargo --config 'profile.dev.package.accelerated.opt-level = 2' test --locked --no-default-features --test scale port_loopback -- --ignored --nocapture
```

## ORB9: Siltglass

Course ID `4` selects Siltglass. Online rooms require Slipstream with two to four players per side. Free Run uses the same collision plates offline with one runner. At 4v4, the court selector cycles Standard, Ravel, Siltglass and back to Standard. The 136-slot break table and packet layout remain the same size. Earlier clients do not understand the new course ID, so all peers need the same build.

The paired loopback test removes a glass fin on the host. Both clients see the same missing panel, a clear diagonal and the adjacent continuous outer lane. [Traversal timings](MAPS.md) measure movement on the local fixed clock, not network latency.

## ORBA: Lantern Cut

The fourth protocol character now uses hexadecimal. All peers in a room must match. Course code 5 selects Lantern Cut on 6–12 per side in Phase Relay or Orbitbreak. There is no additional packet field: the same 136 break slots encode six ramps, two signals, both elevated relay platforms, the screened starts and the rest of the court. The renderer turns off a broken signal's point light locally.

Run `cargo test --locked --no-default-features --test lantern` for the paired UDP join, charge-height, grapple, pass-window, spawn and recovery fixtures. The larger room uses two actual clients and bot fill, not 24 network peers.

## ORBB: Bell Throat

Course ID 6 is the archive at 12–24 per side in Phase Relay or Closed Circuit. Match the build on every peer. The server uses the same 136 fracture slots and course byte as before. Hanging resonators, upper quarters, relays and broken inclines all derive from that state; clients do not exchange geometry or lighting.

The local loopback harness now checks peer masks, score, loaded court and fracture totals at each layout's actual limit rather than assuming 128 slots for every test. It binds an ephemeral loopback port. Run in series to avoid overlapping the sessions:

```sh
cargo test --locked --profile preview --no-default-features --test scale -- --ignored --nocapture --test-threads=1
cargo test --locked --profile preview --no-default-features --test bell -- --include-ignored --nocapture
```

Sample of 720 server ticks per scenario on a shared Linux worker. The p95 column times **server steps**, not client latency. The datagram and bandwidth columns count game payloads, not link headers; rates use measured wall time. These are headless local clients, not human matches, WAN or video benchmarks.

| Court / playlist | Local peers | Server p95 | Largest datagram | Mean send per peer |
| --- | ---: | ---: | ---: | ---: |
| Fusebox / Circuit | 4 | 0.032 ms | 560 B | 111.6 kbit/s |
| Siltglass / Slipstream | 8 | 0.113 ms | 648 B | 145.8 kbit/s |
| Ravel / Orbitbreak | 16 | 0.184 ms | 936 B | 215.1 kbit/s |
| Lantern Cut / Relay | 24 | 0.245 ms | 936 B | 215.1 kbit/s |
| Bell Throat / Circuit | 48 | 0.548 ms | 992 B | 215.9 kbit/s |
| Perihelion / Freight | 128 | 1.379 ms | 1,024 B | 228.2 kbit/s |
| Standard / Freight | 128 | 0.961 ms | 1,024 B | 230.0 kbit/s |
| Standard / Slipstream | 128 | 1.595 ms | 936 B | 207.2 kbit/s |

Every client received at least 180 snapshots with zero observed gaps. The highest measured Standard Slipstream step was 13.121 ms, one step above the 8.33 ms target; that run took 6.231 seconds. The others shown ran in 6.000 seconds. A second Perihelion run recorded a 1.340 ms p95. This does not establish that every machine can sustain 128 peers.

## ORBC: remote motion

Use the same build for all clients and the host. ORBC changes the packet suffix. The rules, contact timing and local prediction have not changed.

**Why a runner sometimes moved backwards.** A frame received between two physics ticks used to show its destination immediately. The next tick then placed the runner a quarter of the way there. A two-client straight-line test measured a 0.4167 m jump during polling and a 0.3125 m rewind on the next tick. It now measures zero for both. A 180° turn in this fixture takes four steps instead of one.

Only remote presentation and loose-core motion use bounded cubic interpolation. Position and velocity come from absolute samples; the curve limits each tangent so a stop cannot carry a pose past the interval's endpoints. Facing takes the short yaw path. New seats, returns from a tag, seat changes, large corrections and round resets snap. Possession and scoring are not interpolated. See [snapshot interpolation](https://gafferongames.com/post/snapshot_interpolation/) and [entity interpolation](https://www.gabrielgambetta.com/entity-interpolation.html).

A freshly observed runner can coast for one extra 30 Hz interval, at most 0.75 m, with a short obstruction check. This is a visual estimate, not a collision or rewind system. In the delayed two-client fixture, the link dropped eight datagrams and the observer missed two snapshots. Stationary steps during a straight run fell from 32 to 2 of 152. This compares the same input script with and without that short extension, not human perception or WAN play.

**Large rooms.** Keep the same carrier, crew, nearest and rotating full records. For each client, estimate which other runners would have drifted furthest from their last sent velocity, weighting nearby actors and changes in tag status more heavily. Use the remaining space for those corrections. Each is an absolute seat and active flag, three 16-bit position components, and three 8-bit velocity components. Full identities, events and the entire fracture state take precedence. A correction cannot introduce a player whose full identity has not arrived. A missed packet needs no retransmitted baseline, although lost updates can leave a pose stale until a later correction or full refresh. Once a whole rotation elapses without a fresh sample, stop projecting that runner. This scheduling borrows the priority principle from [state synchronization](https://gafferongames.com/post/state_synchronization/); it does not use feedback acknowledgements or congestion control.

Run the [serial loopback workload](#orbb-bell-throat) for the following diagnostic. At every fourth simulation tick after the first 64, sample up to eight observers. Compare the remote position displayed just after polling with the host's position **four ticks earlier**, the intended interpolation delay. Exclude inactive subjects, the observer and reset intervals; count unavailable remote poses separately. The near group was within 21 m of the observer. These are p95 spatial errors in game metres, not current-frame hit accuracy, RTT or motion-to-photon delay.

| Court and playlist | Local clients | Near p95, no suffix | Near p95, ORBC | Far p95, ORBC | ORBC send per peer |
| --- | ---: | ---: | ---: | ---: | ---: |
| Fusebox / Circuit | 4 | 0.0027 | 0.0027 | 0.0027 | 111.6 kbit/s |
| Siltglass / Slipstream | 8 | 0.0031 | 0.0031 | 0.0030 | 145.8 kbit/s |
| Ravel / Orbitbreak | 16 | 0.0033 | 0.0033 | 0.0033 | 215.1 kbit/s |
| Lantern Cut / Relay | 24 | 0.0033 | 0.0030 | 0.0188 | 222.9 kbit/s |
| Bell Throat / Circuit | 48 | 0.5444 | 0.0038 | 0.0252 | 247.3 kbit/s |
| Perihelion / Freight | 128 | 2.9285 | 0.1211 | 0.2666 | 283.9 kbit/s |
| Standard / Freight | 128 | 2.7064 | 0.0984 | 0.2664 | 286.0 kbit/s |
| Standard / Slipstream | 128 | 2.8646 | 0.0404 | 0.2317 | 268.8 kbit/s |

The no-suffix sample used the same interpolation and script before adding the optional corrections. To reproduce that control locally, skip the call to `ledger.append` in a test copy of `pack_snapshot` and run only the scale workload. The Perihelion comparison included 34,186 near positions and 124,203 far positions. The tradeoff was 228.2 to 283.9 kbit/s for the average Perihelion client, excluding link headers. A distant pose still missed by as much as 1.607 m in that run.

Every ORBC client received 180 snapshots in each six-second scenario without a gap, and all sampled active subjects were available after warmup. The largest observed datagram was 1,198 bytes. Separate full-tether, full-event tests reached 1,197 bytes on foot and 1,199 in Freight under the 1,200-byte ceiling. In the serial run, Perihelion's server step measured 1.774 ms at p95 but peaked at 11.039 ms, above the 8.33 ms target once. A repeat measured 1.340 ms p95 and 3.090 ms peak. This is a shared Linux worker and headless UDP loopback, not a device or Internet benchmark.

## Desktop room invites

The focused host can explicitly copy the currently displayed invite in the waiting room or while paused. Only the focused Join screen accepts a paste. The desktop client reads plain text once per shortcut. Paste replaces the field only after the numeric address and 16-character code pass the same parser as direct join. An invalid paste leaves manual input alone. A pending paste is discarded if you edit the field, leave the screen, or lose focus. Press Enter separately to connect.

A serial worker keeps operating-system clipboard waits outside the update loop. The text-only [arboard backend](https://docs.rs/arboard/3.7.0/arboard/struct.Clipboard.html) stays alive to serve X11 selections. [Linux support](https://github.com/1Password/arboard#linux) includes Wayland data-control with fallback to X11/XWayland. Type the invite if your desktop does not provide either interface. The clipboard bridge is not compiled into a headless, browser, iOS or Android build.
