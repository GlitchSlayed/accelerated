# Seven courts

Seven collision layouts run in the current build: **Standard**, **Ravel**, **Fusebox**, **Siltglass**, **Lantern Cut**, **Bell Throat** and the experimental **Perihelion**. The host chooses the layout. A local stadium venue on Standard does not add the bank. These are working blockouts, not finished or competitively certified levels.

Read the plans from the blue gate toward the orange gate. The gold diamond is the core; the pink crosses show example break points. Solid mint and dashed orange paths trace two skill lines, not exact collision or guaranteed grapple distances. Only Slipstream and Free Run allow slide-hop chains.

## 01 · Floodwall

**Playable base · 3v3 – 4v4 · Orbitbreak  /  Phase Relay**

Show the high catch. Bring it back underneath.

Deckhands staged the first league matches between flood drills. The salt line on each pier still marks the storm that canceled the finals.

![Floodwall: original route diagram](maps/floodwall.svg)

**Shape of play.** One open spine, two wall lanes and four canopy pockets. The core is exposed at center. Carry wide to charge in Relay, or pass to a runner already under the far canopy.

**A  /  High Water.** Wall-run the long rail. Jump across the side pier and hook the far canopy lip. Release above the low block; catch on the way down.

**B  /  Backwash.** Approach under the opposite awning. Dash behind the center block, cut back through the small gap and sell a pass before turning for the gate.

**Defensive read.** Watch the painted crossbars, not the airborne decoy. A defender at the low block can meet either landing, but gives up the middle pass.

**Break points.** Drop a canopy to erase the sling and reveal the runner below. A broken deck tile forces a jump or a switch to the other rail. The remaining lanes are not indestructible.

**Reset.** Live: both teams return to their marked end with the core at center. Broken panels rebuild on a point. Before that, a damaged spawn has a nearby deck fallback.

**Playtest target.** Run 20 paired openings from each end. Median time to first possession should differ by less than 0.25 s. Repeat with a canopy missing; verify the opposite cut remains possible.

**Light and material.** Salt-gray concrete, warm inspection paint, cold rail lights and a low ringed planet.

## 02 · Ravel

**Playable court  ·  4v4 – 8v8 · Orbitbreak  /  Slipstream**

The crowd can see your entire lap. Use that.

After the last elevated train left Switchyard, its empty platforms became a steep spectator bowl. The station clocks now keep score.

![Ravel: original route diagram](maps/ravel.svg)

**Shape of play.** The [current bank](media/ravel.png) is a ten-panel elevated loop with a straight underpass at each end. Four ramps climb from the post tunnels and another four meet the chalk diamond. The outside is fast and exposed. The inside has cover but forces an early turn.

**A  /  Victory Lap.** Ride the outer bank, wall-jump off the side rail and air-dash to the far chalk corner. Let the carrier draw attention below before asking for the pass.

**B  /  False Start.** In Slipstream, slide-hop down the first ramp. At the crossing, cut across the diamond instead of taking the next bank. Meet a low return pass at the near post.

**Defensive read.** White teeth mark the exits from the bank. Defenders can step inside either exit, but holding one too early opens the reverse diagonal.

**Break points.** Break a ramp to turn the bank transfer into an exposed jump. The direct route does not need any of the eight ramps. The deck itself can still fracture and reprint. Spectator seating sits outside play.

**Reset.** Offset team tunnels feed the two posts, never the midpoint. The launch ramps block sight between opposite pads. Each score restores the course and drops the core on the center mark.

**Checks.** [Route tests](../tests/ravel.rs) cover tunnel sightlines, climbing and descending every ramp, uphill slide-hops, grapple rays, core rebounds, the lower crossing with all eight ramps gone, score resets and two-client replication. The balance target still needs human timing runs: can a clean high route challenge the inside cut while leaving a visible interception window?

**Light and material.** Blue-hour sky, crisp white field paint, dark green deck, cool floodlights and short coral score strips.

## 03 · Fusebox

**Playable prototype · 1v1 – 2v2 · Orbitbreak  /  Closed Circuit**

A figure eight with a decision at the crossing.

Two mail lifts used to trade sacks through a common shaft. Couriers made a sport of beating the second car to the other side.

![Fusebox: original route diagram](maps/fusebox.svg)

**Shape of play.** Two yellow loops cross under a four-section bridge. The upper bridge sees both shutters but not the core directly underneath. Both ends have a two-step side transfer. See the [current layout](media/fusebox.png).

**A  /  Dead Letter.** Wall-jump inside the near lift, hook its top beam and let go just before the bridge. Drop through the opening to catch a carrier leaving below.

**B  /  Return Address.** Start beneath the bridge. Run the inner wall into the far loop, air-jump through the open side and reverse the dash for a cutback to the scoring pad.

**Defensive read.** A blue strip marks both sides of the high crossing. Hold the far door to stop the drop or chase the looping runner; the central divider blocks a view of both.

**Break points.** Shatter the upper grate to open a drop through the bridge. The lower loops and steps have their own breakable sections. Removing the bridge does not automatically remove either lower exit.

**Reset.** Start behind opposite shutter backs. The first turn hides each reset. Restore the grate and return the core to the lower crossing before the next faceoff.

**Checks.** The [route tests](../tests/fusebox.rs) drive ten lower-loop exits at each size with all four upper plates gone, check every pair of opposing pads, pull a grapple anchor away and verify that two local clients receive the same missing bridge plate. Human movement and balance still need review.

**Light and material.** A yellow mail stripe follows the lower loop; pale steel marks the transfer and cold light outlines the upper cut. The surrounding skyline is shared with the selected venue.

## 04 · Siltglass

**Playable · 2v2 – 4v4 Slipstream  /  solo Free Run**

A clean landing beats the straightest line.

These settling pans once kept a floating district in drinking water. After evacuation, couriers learned they could outrun the warning chimes on the spillway.

![Siltglass: original route diagram](maps/siltglass.svg)

**Shape of play.** Two shallow S-curves flank a pair of sunken basins. A spine of raised baffles hides each next turn. The outer lip is longer but avoids the basin climb.

**A  /  Skimming Stone.** In Slipstream, slide-hop across both pale basin seams. Aim the second landing at the inside bend, then use the dash on the uphill exit, not on entry.

**B  /  Reverse Osmosis.** Wall-run the outside of the baffle. Hook the next lip, hold tangential speed and let go early to swing across the S into the defender’s blind return.

**Defensive read.** The white salt ridges telegraph the next landing. A defender on the dry spine can cut the second hop, but cannot also see a carrier tucked against the outside wall.

**Break points.** Breaking the frosted fin removes a wall-run surface while opening a diagonal pass. The coarse dry ledge behind it stays continuous even when both fins are down.

**Reset.** Both teams reset behind shutters. The core starts on the level central island above the low seams, not on a slope.

**In-engine route checks.** The deck has sixteen graded pan tiles and four rising transfers. The [input tests](../tests/siltglass.rs) compare running and chained slide hops, without grapple, dash, carrying, opponents or a speed override. Each line starts from rest. The center leg runs straight between marks. The S leg goes from one outer bay to the opposite bay and must cross the center marker. The hopping script anticipates the turn more strongly to compensate for airborne momentum. Five development offsets and five additional offsets are tested from both directions, including the outside start that first missed center.

| Side size | Straight: 10 runs each, ground / hop | S-bend: 20 runs each, ground / hop |
| --- | ---: | ---: |
| 2 | 3,070 / 2,140 | 7,320 / 5,138 |
| 3 | 3,470 / 2,320 | 8,180 / 5,266 |
| 4 | 4,410 / 2,720 | 10,479 / 5,658 |

Values are total **simulation ticks** at 120 Hz, not render frames or elapsed CPU time. Each comparison cleared the 15% section-time target. These are repeatable route fixtures, not a claim about player speed or full laps. Reproduce with `cargo test --locked --no-default-features --test siltglass -- --nocapture`.

Additional checks cover a wall run on all four fins, a tether releasing when its fin breaks, walking back out after a missed landing with no second jump, hidden opposing pads, and two local clients agreeing on a break. One bot match at each size reached five points. Test real carrier interceptions and scoring balance with human players next.

**Light and material.** Bleached concrete, lilac mineral panels and dark channels sit over the sea. The storm shelf opens above the spillway towers.

## 05 · Lantern Cut

**Playable blockout · 6v6 – 12v12 · Phase Relay / Orbitbreak**

Take the express or disappear between stations.

Residents hung signal boxes under the halted tram bridges to guide stranded commuters. The league kept the lights and turned both platforms into charge points.

![Lantern Cut: original route diagram](maps/lantern-cut.svg)

**Shape of play.** Two upper platforms sit on opposite sides of the concourse, offset by half a station. Each has two end ramps and a narrower transfer at right angles. The stationary core starts on the low line. The overhead relay cannot charge a runner on the floor.

**A / Last Tram.** Take the end ramp toward the raised relay. Swing off the opposite signal, then send the core across the exposed gap. A receiving runner can see the transfer from the other bridge.

**B / Short Transfer.** Run below the lamps. Take the outside wall past the shadow of a platform and jump onto its lip. If the defense follows you out there, the shorter incline from the middle opens behind them.

**Defensive read.** The lamps pick out silhouettes above the hall. Cover the lit exit to force a pass or stay below to intercept the transfer. You cannot see both lines from under a platform.

**Break and reset.** Signal boxes are grapple points. The wires are decoration. A broken box releases an attached hook and extinguishes its light. The walking routes remain. If a platform itself breaks, its ring drops to the surface below. A goal restores the junction, clears the charge, returns the core and sends each side to two screened entrances.

**Traversal checks.** At 6, 8 and 12 per side, a scripted runner from each end reached each platform with either signal missing, using only grounded movement (24 routes). The two moving endpoints on the exposed upper crossing kept line of sight for 60 ticks, or half a second. This checks a pass window, not a guaranteed catch. Both clients in the 12v12 local room saw the broken signal and matching pad locations.

**Bot check.** Fourteen deterministic local fixtures, one per mode at every eligible size, ran to five points or 36,000 ticks. All scored. Phase Relay saw 27 goals in total and Orbitbreak 39. Some fixtures ended only 1–0 or tied at the time limit. These are routing checks, not evidence of competitive balance or human play.

**Light and material.** A moving storm gap lights the skyline. Amber signal clusters hang over turquoise tile, steel service ribs and dark rain-polished flagstones.

## 06 · Bell Throat

**Playable blockout · 12v12 – 24v24 · Closed Circuit / Phase Relay**

Commit to a ring, then steal a spoke.

Water-cooled archives once ran under this bell-shaped roof. Blackened data fins still hum as air moves through the half-drained reservoir.

![Bell Throat: original route diagram](maps/bell-throat.svg)

**Shape of play.** An upper track in four breakable quarters surrounds the open grate. Two lateral inclines rise toward the relays. A third incline, off the scoring axis, transfers a runner to the far side of the track. Four ramps return from the start galleries. The outer ring and the lower hall overlap, so occupying one need not deny the other.

**A / Clock Hand.** Carry speed along the high track, grapple the suspended resonator and cut over the exposed spoke. Release above a teammate's route under the opposite fin.

**B / Undertone.** Enter the low line against traffic. Take the short off-axis incline, dash to a corner of the drum and send the core across before the defense turns.

**Defensive read.** A player holding a charge point sees both the inner approach and an outer turn. The bridge itself hides the low rotation. Cut off the far exit rather than standing on the ring.

**Break and reset.** Breaking a spoke changes the rotation but leaves two other grounded exits. A broken relay quarter drops its marker onto the lower surface. The resonator releases a tether when it breaks. Scoring clears charge, restores the drum, returns the core to the middle and resets teams behind offset screens.

**Route checks.** In the scripted check at 12, 16, 17 and 24 per side, each of the three inner inclines was removed in turn. Runners from both starts still reached the core and both remaining exits without jumping: 48 grounded exit checks. Both clients in a 24v24 bot-filled room saw the same missing spoke and resonator.

**Bot checks.** In the first 13 seconds at 24v24 in each playlist, 48 of 48 got clear of the start galleries; 38 reached the raised rim on foot and 44 crossed the middle band. These categories overlap. A separate sweep ran each playlist at every supported size to five points or 36,000 ticks. All 26 fixtures scored. Fifteen reached five and two were tied at the time limit. The 82 Relay and 105 Circuit goals came from deterministic bot play, not human matches or a balance study.

**Light and material.** An eclipse crosses the archive's oculus above copper ribs, black glass and white registration lamps. Painted circles remain attached to individual slabs, so a broken quadrant opens a real gap in the markings.

## 07 · Perihelion

**Experimental blockout · 32v32 – 64v64 · Phase Relay  /  Freight Relay**

Win the handoff between three smaller fights.

Shielded tram stations once carried workers across the port’s unlit side. The route now sits on the day line, where sunlit cranes throw long shadows into the trench.

![Perihelion: original route diagram](maps/perihelion.svg)

**Shape of play.** Divide the port into two cargo courts and a neutral switchyard. The upper arc has two charge pads and open sightlines. A roofed foot trench feeds three perpendicular exits into the courts.

**A  /  Sun Skipper.** Wall-run the cargo ribs, jump the first exposed seam and tether the underside of the live roof plate over the second. Release over the switchyard for a short pass to the next squad.

**B  /  Night Freight.** Cut through the trench under the switchyard. Grapple the lip of the nearer cross-deck, let go below the roofline, then dash out a side hatch to receive behind the charge escort.

**Defensive read.** Three pale smokestacks identify the transfer hatches from anywhere on the arc. Defenders can rotate by the sheltered inner path but must expose themselves to see the core.

**Break points.** Drop a cargo skybridge to expose a shortcut through the lower court. Four graded decks span the length of the upper arc. Two central transfer ramps and two offset slipways climb from the trench. Either ring drops to the floor when its plate breaks. The wide outer roads take Freight traffic. The entire floor can fracture, so no all-weather route is guaranteed.

**Reset.** Both sides launch from staggered dock rows, clear of the relay pads. A score rebuilds both bridges and resets both teams to their docks. The core returns to the switchyard floor.

**Validation.** The opt-in `count_transfers` test measures the first lateral crossing of each uninterrupted carry, not pickups or passes in place. The design gate is three active exits and no one exit taking more than 30 of 50 crossings per condition. The [network notes](NETWORK.md#orb8-perihelion) separate those bot checks from local UDP measurements. Neither predicts human route balance, graphical frame pacing or WAN performance.

**Light and material.** The cranes and numbered stacks are outside the playable hull and are not grapple anchors. Oxide red gantries, harsh white sun, blue atmospheric limb, high-contrast amber route markings above a graphite undercroft.
