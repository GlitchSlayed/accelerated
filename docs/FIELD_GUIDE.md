# A field guide to the ring

> The alarm lasted eleven minutes. The service board still lists the train as “due.”

**Aerostat, 2041.** In this branch of history, a commuter can cross an ocean in one shift on a ring of moving stations. Eleven minutes without power separated the tracks above Aerostat. Every station had a spare induction core; the gaps between stations were widening. The only people who could deliver those cores in time were the volunteers already working outside.

## The Accelerated

Nobody agreed on what to call them until an exhausted dispatcher shortened “passengers cleared for accelerated transfer” to one word on the board. The name stuck. The first league uniforms still carry transit markings instead of ranks.

- **Level ear:** a second sense of down. In the old stations the floor could become a wall before the lights came back. A runner keeps moving through that turn.
- **Return weave:** under the outer plates, a bundle of artificial tendons remembers the last landing. The signature second jump cashes it in. In Slipstream, a timed slide keeps that memory alive.
- **Compass:** a gyroscope on the spine can twist a fall into a burst. An anchor line hooks into the court itself. If the panel goes, the line goes too.
- **Printer:** a safety field pulls the runner out of a bad fall and reconstructs the field shell back at the approach. The stands call the short absence “missing your stop.”

## The crossing

**Tide** began at the docks. **Ember** began at the furnace district. Turquoise means inbound water service; orange means the morning line. The plain gold **core** is the one piece of equipment nobody is allowed to repaint. Dispatch needs to find it through smoke.

**Pulse** began as a pair of station bells mounted on a fork. A runner rings them together to push a crowd apart or vault off the deck. Floodwall’s **P-07 Bellweather** still wears the ochre inspection marks it picked up working Lock Twelve. When its blue-green rim lights, old dispatchers swear they can hear the last train home. **Shear** traces the curved light of the shutters used to divide a train. Its narrow sweep rewards getting close. Neither device stayed in service after the ring reopened; both found a second life in the league.

In **Orbitbreak**, only a living handoff counts. **Phase Relay** adds a detour to one of the old substations. **Slipstream** recalls the couriers who slid beneath the closing gates. **Free Run** is the empty first shift, before the barriers go up and the stands fill.

## Makers

The **Dawn Union** made a promise to the families on the first rescue train: every crew member would be recognizable, even upside down. **Harbor Nine** turned dock hardware into heavy, blunt forms. **Quiet Hours** came from the couriers who ran the unofficial night service. Their work has small lights and conspicuous gaps.

**Kiln Four** casts porcelain in the old heat district. **Aster Works** still uses the curves of the departure halls. **East Loom** keeps paper tickets and cloth banners alive. **Sign Office** owns neither a factory nor a team; its two archivists remember what the marks mean.

Each of the [36 catalog entries](../src/equipment.rs) carries its own maker and incident in the Equipment screen. A part cannot be added through the catalog constructor without both. Family, color and finish are independent of allegiance. Choosing one changes no match statistic.

## The other shifts

The **Spur** is a dead-end service platform where two couriers learned to trade the core. **Aerostat** is the original six-seat transfer. **Exchange** uses the width of the old ticket concourse. **Viaduct** follows the footprint of a freight bridge. **Causeway** was widened to land the night evacuation train. **Terminus** commemorates the full muster: sixty-four runners on each side of a gap, all waiting for the signal. These names mark different scales of the same reconstruction.

## Closed Circuit

Closed Circuit began as a night exhibition. The league shut the shutters and let four workshops project colored light across the deck. Even the best seats in the house could follow a runner through the dark.

| Instrument | Maker | Origin |
| --- | --- | --- |
| Glint | Sign Office | The ticket machine made a note for every survivor counted at the gates. Its first exhibition ran for so long that the melody turned into one continuous tone. |
| Chorus | Dawn Union | Three pulses, one for each train to return before the line went silent. No conductor in the union will let the last beat be cut short. |
| Aureole | Kiln Four | A luminous ring in the shape of the heat district’s first furnace. When a runner calls it up, a little dawn rises over the deck. |
| Nocturne | Quiet Hours | The final night train vanished where a rose line crossed a service map. Couriers trace that curve in light. The league insisted the warning ring remain visible long enough for a rival to step away. |

### Reading a rig in motion

The league kept the clocks when the stations closed. Each one used to mark departures. The sports versions show heat instead, so even a courier who learned the old timetable can read them. The last two marks turn red together when the visor warns of heat. The small symbol in the middle names the shop. It never represents a second resource.

- **Sign Office:** a single notched mark under Glint’s worn brass ticket comb.
- **Dawn Union:** three vertical strokes matching the three raised ceramic fins on Chorus.
- **Kiln Four:** a gold circle beneath the furnace arch on Aureole.
- **Quiet Hours:** three sections of the concourse clock wrap around Nocturne’s grip. Minute marks follow the rose line up the dark glass.
- **Aster Works:** nine mismatched ceramic plates surround Shear’s inner lane. The ochre plate marks the service door.

Close models and distant silhouettes are separate meshes. Up to ten nearby runners use the more detailed versions, in addition to your own. The first-person dials read the current player’s match state; decorative parts have no collision bounds, and swapping the art never changes reach.

## Freight Relay

The league kept ten dispatch numbers from the evacuation. The amber tire mark was once a chalk line. During the blackout a yard marshal could see a stalled wheel from the far platform. The new wheels carry it in enamel. The frame you choose determines how you move. All four outer sections can be lost separately from the central carriage. In a crew frame, the second player gets a Chorus link until they disembark.

| Key | Frame | Workshop | Role / rig | What survived |
| --- | --- | --- | --- | --- |
| 1 | Needle | Quiet Hours | Solo scout / Glint | A dispatch rider ducked under the last closing station door. The enamel scratch is part of every livery. |
| 2 | Bell Cart | Harbor Nine | Crew runner / Chorus | Yard bells had two operators, one coming on duty while the other slept in the cab. The roof reader scanned the gate number to wake the next shift. |
| 3 | Turnpike | Dawn Union | Crew transport / Glint | Its open deck carried the first relief shift to the gap. Their numbered seats became the team roster. |
| 4 | Mistral | East Loom | Side skate / Chorus | The ferry went sideways wherever the dock wind turned. Local couriers made that drift a sport. |
| 5 | Bedrock | Kiln Four | Heavy breaker / Pulse | Five black wheels flank each side, one for each casting crew that brought a furnace mascot to the league. |
| 6 | Vesper | Sign Office | Relay support / Aureole | Its violet echo marked the nearest working substation during the night shift. |
| 7 | Lark | Quiet Hours | Interceptor / Glint | Morning dispatch once raced the first tram, skimming the wires to reach the far platform. |
| 8 | Harbor | Harbor Nine | Air transport / Chorus | Its two luminous arches were the only light most passengers saw before the transfer. |
| 9 | Cinder | Kiln Four | Heavy air / Aureole | An old furnace door rose over the gallery at opening night. The team still wears its scorch marks. |
| 0 | Weaver | East Loom | Repair tender / Glint | The fabric tram carried the last spare strip of the ring. Today it brings back missing modules. |
