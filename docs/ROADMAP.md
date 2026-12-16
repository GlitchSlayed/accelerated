# Development plan

The first courts share one simulation for bot matches, a player-hosted room and a dedicated server. The most important result is that players can trust the same gate, grapple anchors and broken floor on every machine.

## Current slice

- Seven host-selectable layouts: Standard, the Fusebox duel bridge, the banked Ravel stadium, the Siltglass settling pans, Lantern Cut station, the Bell Throat archive and Perihelion, an experimental 32–64 per side port. Standard can also use the stadium scenery without its bank.
- Five competitive playlists and one solo movement lab. Freight Relay adds ten frames, one passenger on crew frames, modular damage and service on an enlarged court.
- Twelve independent cosmetic slots with thirty-six original parts, in-game maker histories, local save and visual replication.
- Single-player bot fill and configurable rooms from one to 64 per side; 128-client loopback measured, WAN play unverified.
- Original procedural hard-surface characters and gear, a shared-mesh 13-joint rig for nearby runners, six playable rigs, two-team UI, scoreboard, a pre-match dispatch board and reactive sound cues.
- Fixed-rate motion, slide chains, double jumps, wall runs, grappling and sections that fracture and reprint.
- Offline WebGPU and landscape touch paths. [Build coverage](PREVIEWS.md) is separate from hardware validation.

## Next playable milestones

1. Continue the first shaped-shell and procedural material pass. Aim for realistic proportions, layered salvaged armor, worn steel, monumental cast concrete and saturated route lights. Keep the render detail separate from the simple collision model. Test close, mid and distant detail levels against real hardware before setting performance targets.
2. Evaluate the port roads with human crews, then develop a dedicated smaller vehicle court. Tune contact between vehicles, crew seating and individual handling profiles. Keep the standard foot-only playlists available.
3. Tune the spacing, passing behavior and large-battle courts. Test worst-case tick spikes and congestion response under sustained load. Playtest the network under real-world conditions. Track prediction spikes and late input, test multiple screen sizes and investigate congestion control and matchmaking only once direct rooms feel right.
4. Improve collision edges and grapple feedback, then add another arena, custom match options, spectator controls and replays. Test hardware controllers, headphones, core visibility, photo sensitivity and non-color team cues before a broad release.

No dates, public relay service, ranked ladder or licensing change are promised.
