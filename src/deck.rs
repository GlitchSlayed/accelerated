//! Only the selected court owns render handles. Local profiles and foreground
//! effects are independent. A room warms the matching level before countdown;
//! changing team count inside the same layout only changes transforms.
use crate::{
    art,
    game::{Screen, Session},
    geo::Model,
    horizon::Horizon,
    scene::{Part, Venue},
};
use accelerated::{
    arena::{Arena, Tile},
    format::Course,
    sim::{Match, Mode, WIN, team},
};
use bevy::{light::NotShadowCaster, prelude::*};

#[derive(Resource)]
pub struct Surfaces {
    pub stone: Handle<StandardMaterial>,
    pub lamp: Handle<StandardMaterial>,
    pub enamel: Handle<StandardMaterial>,
}
#[derive(Component)]
pub struct Mounted;
#[derive(Component)]
pub struct Signal(usize);

pub fn update_signals(
    session: Res<Session>,
    game: Res<Match>,
    mut lamps: Query<(&Signal, &mut Transform, &mut Visibility)>,
) {
    for (lamp, mut tf, mut vis) in &mut lamps {
        let tile = game.arena.tiles[lamp.0];
        let next = if !session.lobby() && tile.active() {
            Visibility::Visible
        } else {
            Visibility::Hidden
        };
        if next != *vis {
            *vis = next;
        }
        let p = tile.at - Vec3::Y * 1.11;
        if tf.translation != p {
            tf.translation = p;
        }
    }
}
#[derive(Clone, Copy, PartialEq, Eq)]
pub struct Layout {
    course: Course,
    pub site: Venue,
}
impl Layout {
    pub fn new(course: Course, stands: bool) -> Self {
        let site = match course {
            Course::BellThroat => Venue::Archive,
            Course::LanternCut => Venue::Station,
            Course::Perihelion => Venue::Perihelion,
            Course::Siltglass => Venue::Siltglass,
            Course::Ravel => Venue::Stadium,
            _ if stands => Venue::Stadium,
            _ => Venue::Floodwall,
        };
        Self { course, site }
    }
    fn for_screen(self, screen: Screen, studio: bool, connecting: bool) -> Option<Self> {
        (!studio
            && !connecting
            && matches!(screen, Screen::Playing | Screen::Paused | Screen::Room))
        .then_some(self)
    }
    // Render the unscaled slot geometry once. The simulation owns the scaled
    // positions and break state, including partially destroyed live joins.
    fn field(self) -> (Arena, fn(Tile) -> Model) {
        match self.course {
            Course::Standard if self.site == Venue::Stadium => {
                (Arena::new(), crate::stadium::court)
            }
            Course::Standard => (Arena::new(), art::tile),
            Course::Ravel => (Arena::ravel(), crate::stadium::ravel),
            Course::Fusebox => (Arena::fusebox(), crate::fusebox::tile),
            Course::Perihelion => (Arena::perihelion(), crate::port::tile),
            Course::BellThroat => (Arena::bell(), crate::belfry::tile),
            Course::LanternCut => (Arena::lantern(), crate::station::tile),
            Course::Siltglass => (Arena::siltglass(), crate::silt::tile),
        }
    }
    fn horizon(self) -> (Model, Vec4) {
        match self.site {
            Venue::Archive => (crate::belfry::vault(), Vec4::NEG_Y),
            Venue::Station => (crate::station::exchange(), Vec4::NEG_X),
            Venue::Floodwall => (art::sky(), Vec4::ZERO),
            Venue::Stadium => (crate::stadium::bowl(), Vec4::X),
            Venue::Siltglass => (crate::silt::coast(), Vec4::Z),
            Venue::Perihelion => (crate::port::skyline(), Vec4::Y),
        }
    }

    // The callback consumes one mesh at a time. Avoid a second complete
    // set of CPU buffers while replacing a venue.
    fn bake(self, mut add: impl FnMut(Part, Mesh)) -> Vec4 {
        let (arena, draw) = self.field();
        for (i, t) in arena.tiles.into_iter().enumerate() {
            add(Part::Tile(i, self.course), draw(t).cast_at(t.at));
        }
        let (horizon, mood) = self.horizon();
        add(Part::Sky(self.site), horizon.formwork());
        if self.site == Venue::Stadium {
            add(Part::Lamps, crate::stadium::lamps().finish());
            for side in 0..2 {
                for n in 0..=WIN {
                    add(
                        Part::Board(side, n),
                        crate::stadium::board(side, n).finish(),
                    );
                }
            }
        }
        mood
    }
}

#[derive(Resource, Default)]
pub struct Desired(pub Option<Layout>);

pub fn select(s: Res<Session>, g: Res<Match>, mut wanted: ResMut<Desired>) {
    let next = Layout::new(g.teams.course(), s.stadium).for_screen(
        s.screen,
        s.view.studio(),
        s.connecting(),
    );
    if wanted.0 != next {
        wanted.0 = next;
    }
}

#[allow(clippy::too_many_arguments)]
pub fn mount(
    mut commands: Commands,
    requested: Res<Desired>,
    mut current: Local<Option<Layout>>,
    surfaces: Res<Surfaces>,
    existing: Query<Entity, With<Mounted>>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut horizons: ResMut<Assets<Horizon>>,
) {
    if *current == requested.0 {
        return;
    }
    for e in &existing {
        commands.entity(e).despawn();
    }
    *current = requested.0;
    let Some(layout) = requested.0 else {
        return;
    };
    let mood = layout.bake(|part, mesh| {
        let material = if matches!(part, Part::Board(..) | Part::Lamps) {
            &surfaces.lamp
        } else {
            &surfaces.stone
        };
        let mut entity = commands.spawn((
            Mounted,
            part,
            Mesh3d(meshes.add(mesh)),
            MeshMaterial3d(material.clone()),
            Visibility::Hidden,
        ));
        if !matches!(part, Part::Tile(..)) {
            entity.insert(NotShadowCaster);
        }
    });
    let site = layout.site;

    commands.spawn((
        Mounted,
        Part::Dome(site),
        Mesh3d(meshes.add(crate::viaduct::atmosphere())),
        MeshMaterial3d(horizons.add(Horizon { mood })),
        Visibility::Hidden,
        NotShadowCaster,
    ));
    if site == Venue::Station {
        // A hanging signal takes its own pool of amber light with it when
        // fractured. The player-facing camera never controls lamp visibility.
        for (id, t) in Arena::lantern().tiles.iter().enumerate() {
            if t.kind == accelerated::arena::Kind::Canopy && t.at.y > 8. {
                commands.spawn((
                    Mounted,
                    Signal(id),
                    PointLight {
                        color: crate::geo::rgb(0xff9e49),
                        intensity: 75000.,
                        range: 14.,
                        radius: 0.64,
                        ..default()
                    },
                    Visibility::Hidden,
                ));
            }
        }
    }
    if site == Venue::Siltglass {
        commands.spawn((
            Mounted,
            Part::Ocean,
            Mesh3d(meshes.add(Plane3d::default().mesh().size(456., 456.))),
            MeshMaterial3d(horizons.add(Horizon { mood: Vec4::W })),
            Visibility::Hidden,
            NotShadowCaster,
        ));
    }
}

#[derive(Component)]
pub struct Chassis;

// The entire catalogue is shared between players. Load it ahead of a Freight
// room, not on the first frame swap or for modes that can never display it.
#[allow(clippy::too_many_arguments)]
pub fn mount_fleet(
    mut commands: Commands,
    game: Res<Match>,
    requested: Res<Desired>,
    mut count: Local<usize>,
    surfaces: Res<Surfaces>,
    existing: Query<Entity, With<Chassis>>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut fleet: ResMut<crate::fleet::Library>,
) {
    let wanted = if requested.0.is_some() && game.mode == Mode::Convoy {
        game.count()
    } else {
        0
    };
    if *count == wanted {
        return;
    }
    for e in &existing {
        commands.entity(e).despawn();
    }
    *count = wanted;
    if wanted == 0 {
        *fleet = default();
        return;
    }
    if fleet.0.is_empty() {
        *fleet = crate::fleet::Library::bake(&mut meshes);
    }
    for w in 0..crate::gear::pool(wanted) {
        commands.spawn((
            Chassis,
            Part::Wheel(w),
            crate::chase::range(0),
            Mesh3d(fleet.wheel(0, 0).clone()),
            MeshMaterial3d(surfaces.enamel.clone()),
            Visibility::Hidden,
        ));
    }
    for i in 0..wanted {
        for module in 0..crate::fleet::PARTS {
            commands.spawn((
                Chassis,
                Part::Vehicle(i, module),
                crate::chase::range(0),
                Mesh3d(fleet.get(team(i), 0, module, true).clone()),
                MeshMaterial3d(surfaces.enamel.clone()),
                Visibility::Hidden,
            ));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn room_reuses_its_ground_and_equipment_preview_needs_no_world() {
        let x = Layout::new(Course::Siltglass, false);
        let room = x.for_screen(Screen::Room, false, false);
        assert!(room.is_some());
        assert!(x.for_screen(Screen::Menu, false, false).is_none());
        assert!(x.for_screen(Screen::Playing, true, false).is_none());
        assert!(x.for_screen(Screen::Room, false, true).is_none());
        assert!(x.for_screen(Screen::Playing, false, false) == room);
        assert!(x.for_screen(Screen::Paused, false, false) == room);
        assert!(x == Layout::new(Course::Siltglass, true));
        assert!(Layout::new(Course::Standard, true) != Layout::new(Course::Standard, false));
    }

    fn assets() -> App {
        let mut app = App::new();
        app.add_plugins((bevy::app::TaskPoolPlugin::default(), AssetPlugin::default()))
            .init_asset::<Mesh>()
            .init_asset::<Horizon>()
            .init_resource::<Desired>()
            .insert_resource(Surfaces {
                stone: default(),
                lamp: default(),
                enamel: default(),
            });
        app
    }

    #[test]
    fn freight_only_loads_for_its_active_crew_and_releases_assets_on_exit() {
        let mut app = assets();
        app.init_resource::<crate::fleet::Library>()
            .insert_resource(Match::new(Mode::Convoy))
            .add_systems(Update, mount_fleet);
        let update = |app: &mut App| {
            app.update();
            app.update(); // AssetPlugin observes dropped mesh handles on the next frame.
            let w = app.world_mut();
            let spawned = w.query_filtered::<Entity, With<Chassis>>().iter(w).count();
            let m = w.resource::<Assets<Mesh>>();
            (
                spawned,
                m.len(),
                m.iter()
                    .map(|(_, v)| {
                        v.get_vertex_buffer_size()
                            + v.get_index_buffer_bytes().map_or(0, |a| a.len())
                    })
                    .sum::<usize>(),
            )
        };
        assert_eq!(update(&mut app), (0, 0, 0));
        app.world_mut().resource_mut::<Desired>().0 = Some(Layout::new(Course::Standard, false));
        let (n, len, bytes) = update(&mut app);
        assert_eq!(
            n,
            app.world().resource::<Match>().count() * crate::fleet::PARTS
                + crate::gear::pool(app.world().resource::<Match>().count())
        );
        assert_eq!(
            len,
            4 * accelerated::convoy::FLEET.len() * crate::fleet::PARTS
                + 6 * crate::gear::GROUND.len()
        );
        println!("FREIGHT: models={len} packed={bytes}");
        let first = app
            .world()
            .resource::<crate::fleet::Library>()
            .get(0, 0, 0, false)
            .id();
        app.world_mut().resource_mut::<Match>().teams =
            accelerated::format::Teams::new(64).unwrap();
        assert_eq!(
            update(&mut app),
            (
                128 * crate::fleet::PARTS + crate::gear::pool(128),
                len,
                bytes
            )
        );
        assert_eq!(
            app.world()
                .resource::<crate::fleet::Library>()
                .get(0, 0, 0, false)
                .id(),
            first
        );
        app.world_mut().resource_mut::<Match>().mode = Mode::Practice;
        assert_eq!(update(&mut app), (0, 0, 0));
    }

    #[test]
    #[ignore = "Build and count the complete original court geometry budget"]
    fn resident_course_bytes_and_lifetimes() {
        let mut app = assets();
        app.add_systems(Update, mount);
        fn row(app: &mut App, next: Option<Layout>) -> (usize, usize, usize, Vec<Entity>) {
            app.world_mut().resource_mut::<Desired>().0 = next;
            app.update();
            app.update();
            let w = app.world_mut();
            let mut query = w.query_filtered::<(Entity, &Part, &Mesh3d), With<Mounted>>();
            let mut ids = Vec::new();
            let mut slots = 0;
            let mut payload = 0;
            let mut scenery = 0;
            let mut seen = std::collections::BTreeSet::new();
            for (entity, part, h) in query.iter(w) {
                let m = w.resource::<Assets<Mesh>>().get(&h.0).unwrap();
                let bytes =
                    m.get_vertex_buffer_size() + m.get_index_buffer_bytes().map_or(0, |i| i.len());
                if let Part::Tile(i, c) = part {
                    assert_eq!(*c, next.unwrap().course);
                    assert!(seen.insert(*i));
                    slots += 1;
                    payload += bytes;
                } else {
                    scenery += bytes;
                }
                ids.push(entity);
            }
            ids.sort();
            assert_eq!(w.resource::<Assets<Mesh>>().len(), ids.len());
            assert_eq!(
                w.resource::<Assets<Horizon>>().len(),
                next.map_or(0, |k| if k.site == Venue::Siltglass { 2 } else { 1 })
            );

            if next.is_some() {
                assert_eq!(slots, 136);
            }
            (payload, scenery, slots, ids)
        }
        assert!(row(&mut app, None).3.is_empty());
        let mut original = 0;
        let mut maximum = 0;
        for c in [
            Course::Standard,
            Course::Fusebox,
            Course::Ravel,
            Course::Perihelion,
            Course::Siltglass,
        ] {
            let key = Some(Layout::new(c, false));
            let (ground, sky, _, first) = row(&mut app, key);
            let (_, _, _, second) = row(&mut app, key);
            assert_eq!(first, second);
            original += ground + if c == Course::Fusebox { 0 } else { sky };
            maximum = maximum.max(ground + sky);
            println!(
                "COURT {c:?}: slots={ground} scenery={sky} packed={}",
                ground + sky
            );
        }
        let (slots, sky, _, _) = row(&mut app, Some(Layout::new(Course::LanternCut, false)));
        println!("COURT Lantern Cut: packed={}", slots + sky);
        assert!(slots + sky < 55000000);
        let (slots, sky, _, _) = row(&mut app, Some(Layout::new(Course::BellThroat, false)));
        println!("COURT Bell Throat: packed={}", slots + sky);
        assert!(slots + sky < 55000000);
        // The previous desktop build created all five tile sets and all
        // four sky sets at start, including one shared Floodwall skyline.
        println!("COURTS all={original} largest={maximum}");
        assert!(maximum * 2 < original);
        assert_eq!(row(&mut app, None).3.len(), 0);
    }
}
