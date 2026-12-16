# Orbitbreak room protocol

A match has six slots. Humans take seats in the order Tide 1, Ember 1, Tide 2, Ember 2, Tide 3, Ember 3. Unoccupied seats run the same input-driven movement code as humans. When a participant leaves or times out, the bot resumes that seat. The room ends when its listen host exits; there is no host migration.

## Why this architecture?

The shared Rust simulation is one bounded state object, not a collection of networked render entities. For Bevy 0.17.3, the upstream compatibility charts list [Lightyear 0.25](https://github.com/cBournhonesque/lightyear#supported-bevy-version), [bevy_renet 3.0](https://github.com/lucaspoffo/renet/blob/master/bevy_renet/README.md) and [Replicon 0.36–0.37](https://github.com/simgine/bevy_replicon#bevy-compatibility). Those are good candidates if the arena expands substantially. For this small fixed-size court, a nonblocking UDP socket and a manually bounded binary format keep the client and headless server on one movement model, without a second replicated ECS.

- **Authority:** The host steps at 120 Hz. A peer can submit a validated cosmetic selection, movement direction, aim and button state, never a position, score, collision result or ownership change. At most one movement command is consumed per player per step. Missing frames reuse held movement briefly, never button edges.
- **Responsiveness:** The client moves immediately and retains unacknowledged inputs. After each authoritative snapshot it restores the local runner's position, velocity, wall normal, jump timers, slide chain, grapple and other movement state, then replays outstanding commands. Small visual corrections decay. Contacts, tackles, possession, scoring and arena damage remain authoritative. See [Gabriel Gambetta's prediction and reconciliation model](https://www.gabrielgambetta.com/client-side-prediction-server-reconciliation.html).
- **Packet loss:** Send recent input history, normally at 60 packets/second, with immediate sends on action edges. Repeated sequences are deduplicated. Remote motion interpolates over one nominal 30 Hz snapshot interval. See Glenn Fiedler on [redundant input](https://gafferongames.com/post/state_synchronization/) and [snapshot interpolation](https://gafferongames.com/post/snapshot_interpolation/).
- **Recovery:** Each frame carries the full score, clock, six runner states, core, phase charge, damage and reprint time for every tile. The next valid frame repairs stale topology without retransmitting old debris. Cosmetic fragments are simulated locally. Old snapshots are dropped. Messages are bounded at 1,200 bytes.
- **Rooms:** The room code is random per server instance. A [BLAKE3 keyed authenticator](https://docs.rs/blake3/latest/blake3/fn.keyed_hash.html) covers each datagram. A session nonce separates participants. This is **not encryption or a player identity service**: all invite holders share the room secret. Use a private network with trusted players. Do not post an active invite publicly.

## Verification

Run the direct two-peer test and the impaired-link test with:

```sh
cargo test --locked --no-default-features --test transport -- --nocapture
```

The appearance field is a 32-bit word with twelve two-bit selectors. The fourth value of each selector and the unused high bits are rejected. The host echoes all six validated outfits in each snapshot; a round-trip test checks the result on a second client. Selection never enters the physics code. Use the same build on every peer.

The transport tests use real loopback UDP sockets, not a mocked network interface. One test deliberately delays, drops, duplicates and reorders datagrams in simulation time. It checks score and tile agreement, input acknowledgements, bounded packet size and departure. Another holds two clients in a listen lobby until the host launches the round.

For a wall-clock smoke test, start a server bound to 127.0.0.1:0, copy the generated invite, and run the following from two other terminals. The bot reports snapshot gaps, smoothed command-echo timing and maximum movement correction. These are neither display latency nor an estimate of internet ping.

```sh
cargo run --locked --no-default-features -- --bot "IP:PORT#ROOMCODE" --seconds 15
```

## Limits

No matchmaking service, account system, public-server hardening, encryption, automatic NAT traversal, sophisticated congestion control or server rewind for high-latency strikes. A two-machine internet trial remains necessary before making wide-area latency claims. The protocol version in the header must change when a wire layout changes.
