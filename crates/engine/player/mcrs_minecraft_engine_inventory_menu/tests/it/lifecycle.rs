use bevy_app::Update;
use bevy_ecs::entity::Entity;
use bevy_ecs::observer::On;
use bevy_ecs::resource::Resource;
use bevy_ecs::system::Commands;
use bevy_ecs::system::Res;
use mcrs_minecraft_engine_inventory_menu::CloseOrigin;
use mcrs_minecraft_engine_inventory_menu::MenuClosed;
use mcrs_minecraft_engine_inventory_menu::MenuOpenCheck;
use mcrs_minecraft_engine_inventory_menu::MenuOpened;
use mcrs_minecraft_engine_slots::Slots;

use crate::fixture::Logged;
use crate::fixture::app;
use crate::fixture::close;
use crate::fixture::log;
use crate::fixture::menus;
use crate::fixture::open;
use crate::fixture::seen;

#[test]
fn a_second_open_closes_the_menu_above_the_first() {
    let mut app = app();
    let viewer = app.world_mut().spawn_empty().id();
    let first = open(&mut app, viewer, &[]);
    let above = open(&mut app, viewer, &[]);
    let next = open(&mut app, viewer, &[]);

    assert_eq!(
        log(&app),
        [
            Logged::Opened(first),
            Logged::Opened(above),
            Logged::Closed(above),
            Logged::Opened(next),
        ]
    );
    assert_eq!(menus(&app, viewer), [first, next]);
    assert!(app.world().get_entity(above).is_err());
    let seen = seen(&app);
    assert_eq!(
        seen.opened,
        [first, above, next].map(|menu| MenuOpened { viewer, menu })
    );
    assert_eq!(
        seen.closed,
        [MenuClosed {
            viewer,
            menu: above,
            origin: CloseOrigin::Game,
        }]
    );
}

#[test]
fn close_despawns_the_menu_above_the_first_and_keeps_the_first() {
    let mut app = app();
    let viewer = app.world_mut().spawn_empty().id();
    let first = open(&mut app, viewer, &[]);
    let above = open(&mut app, viewer, &[]);
    close(&mut app, viewer);
    close(&mut app, viewer);

    assert_eq!(
        log(&app),
        [
            Logged::Opened(first),
            Logged::Opened(above),
            Logged::Closed(above),
            Logged::Closed(first),
        ]
    );
    assert_eq!(menus(&app, viewer), [first]);
    assert!(app.world().get_entity(above).is_err());
}

#[test]
fn a_refused_check_opens_no_menu_above_the_first() {
    let mut app = app();
    app.add_observer(|mut check: On<MenuOpenCheck>| check.refuse());
    let viewer = app.world_mut().spawn_empty().id();
    let first = open(&mut app, viewer, &[]);
    open(&mut app, viewer, &[]);

    assert_eq!(log(&app), [Logged::Opened(first)]);
    assert_eq!(menus(&app, viewer), [first]);
    assert_eq!(
        seen(&app).opened,
        [MenuOpened {
            viewer,
            menu: first
        }]
    );
}

#[derive(Resource)]
struct Doomed(Entity);

#[test]
fn a_despawned_part_holder_closes_the_open_menu_in_the_same_update() {
    let mut app = app();
    let holder = app.world_mut().spawn(Slots::new(3)).id();
    let viewer = app.world_mut().spawn(Slots::new(3)).id();
    let first = open(&mut app, viewer, &[viewer, holder]);
    let above = open(&mut app, viewer, &[viewer, holder]);
    app.insert_resource(Doomed(holder)).add_systems(
        Update,
        |doomed: Res<Doomed>, mut commands: Commands| {
            commands.entity(doomed.0).try_despawn();
        },
    );
    app.update();

    assert_eq!(log(&app).last(), Some(&Logged::Closed(above)));
    assert_eq!(menus(&app, viewer), [first]);
    assert!(app.world().get_entity(above).is_err());
}

#[test]
fn ccs_mnu_001_002_two_viewers_share_both_chest_holders_but_not_player_slots() {
    use mcrs_minecraft_engine_inventory_menu::{MenuButtons, MenuCommandsExt, MenuParts, Menus};
    use mcrs_minecraft_engine_slots::SlotRef;
    use mcrs_minecraft_inventory_menu::MenuLayout;

    let mut app = app();
    let world = app.world_mut();
    let right = world.spawn(Slots::new(27)).id();
    let left = world.spawn(Slots::new(27)).id();
    for _ in 0..2 {
        let viewer = world.spawn(Slots::new(36)).id();
        let layout = MenuLayout::of(MenuLayout::DOUBLE_CHEST_KIND).unwrap();
        let parts = MenuParts::new([right, viewer, left]).unwrap();
        world
            .commands()
            .entity(viewer)
            .open_menu(layout, parts, MenuButtons::default());
        world.flush();
        let menu = world.get::<Menus>(viewer).unwrap().open().unwrap();
        let layout = world.get::<MenuLayout>(menu).unwrap();
        let parts = world.get::<MenuParts>(menu).unwrap();
        for (slot, holder, index) in [
            (0, right, 0),
            (26, right, 26),
            (27, left, 0),
            (53, left, 26),
            (54, viewer, 9),
            (89, viewer, 8),
        ] {
            assert_eq!(
                layout.entry(slot).and_then(|entry| parts.slot(entry)),
                Some(SlotRef { holder, index })
            );
        }
    }
}
