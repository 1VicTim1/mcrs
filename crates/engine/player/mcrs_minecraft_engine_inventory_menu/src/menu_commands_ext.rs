use bevy_ecs::entity::Entity;
use bevy_ecs::system::EntityCommands;
use bevy_ecs::world::EntityWorldMut;
use bevy_ecs::world::World;
use mcrs_minecraft_engine_slots::Slots;
use mcrs_minecraft_inventory_menu::MenuLayout;

use crate::CloseOrigin;
use crate::MenuButtons;
use crate::MenuClosed;
use crate::MenuOf;
use crate::MenuOpenCheck;
use crate::MenuOpened;
use crate::MenuParts;
use crate::MenuTitle;
use crate::Menus;

pub trait MenuCommandsExt {
    fn open_menu(
        &mut self,
        layout: MenuLayout,
        parts: MenuParts,
        buttons: MenuButtons,
    ) -> &mut Self;
    fn open_titled_menu(
        &mut self,
        layout: MenuLayout,
        parts: MenuParts,
        buttons: MenuButtons,
        title: MenuTitle,
    ) -> &mut Self;
    fn close_menu(&mut self) -> &mut Self;
    fn close_menu_from_viewer(&mut self) -> &mut Self;
}

impl MenuCommandsExt for EntityCommands<'_> {
    fn open_menu(
        &mut self,
        layout: MenuLayout,
        parts: MenuParts,
        buttons: MenuButtons,
    ) -> &mut Self {
        self.queue_silenced(move |viewer: EntityWorldMut| {
            let id = viewer.id();
            open(viewer.into_world_mut(), id, layout, parts, buttons, None);
        })
    }

    fn open_titled_menu(
        &mut self,
        layout: MenuLayout,
        parts: MenuParts,
        buttons: MenuButtons,
        title: MenuTitle,
    ) -> &mut Self {
        self.queue_silenced(move |viewer: EntityWorldMut| {
            let id = viewer.id();
            open(
                viewer.into_world_mut(),
                id,
                layout,
                parts,
                buttons,
                Some(title),
            );
        })
    }

    fn close_menu(&mut self) -> &mut Self {
        self.queue_silenced(|viewer: EntityWorldMut| {
            let id = viewer.id();
            close(viewer.into_world_mut(), id, CloseOrigin::Game);
        })
    }

    fn close_menu_from_viewer(&mut self) -> &mut Self {
        self.queue_silenced(|viewer: EntityWorldMut| {
            let id = viewer.id();
            close(viewer.into_world_mut(), id, CloseOrigin::Viewer);
        })
    }
}

fn open(
    world: &mut World,
    viewer: Entity,
    layout: MenuLayout,
    parts: MenuParts,
    buttons: MenuButtons,
    title: Option<MenuTitle>,
) {
    let has_first = world
        .get::<Menus>(viewer)
        .is_some_and(|menus| menus.first().is_some());
    if has_first {
        let mut check = MenuOpenCheck::new(viewer);
        world.trigger_ref(&mut check);
        if check.is_refused() {
            return;
        }
    }
    let above_first = world
        .get::<Menus>(viewer)
        .is_some_and(|menus| menus.open() != menus.first());
    if above_first {
        close(world, viewer, CloseOrigin::Game);
        if world.get_entity(viewer).is_err() {
            return;
        }
    }
    let layout = match parts.holders() {
        &[right, player, left]
            if player == viewer
                && layout.kind() == Some(MenuLayout::DOUBLE_CHEST_KIND)
                && right != left
                && right != viewer
                && left != viewer
                && [right, left].into_iter().all(|half| {
                    world
                        .get::<Slots>(half)
                        .is_some_and(|slots| slots.len() == 27)
                }) =>
        {
            layout.with_chest_halves()
        }
        _ => layout,
    };
    let mut menu = world.spawn((layout, parts, buttons, MenuOf(viewer)));
    if let Some(title) = title {
        menu.insert(title);
    }
    let menu = menu.id();
    world.trigger(MenuOpened { viewer, menu });
}

fn close(world: &mut World, viewer: Entity, origin: CloseOrigin) {
    let Some(menus) = world.get::<Menus>(viewer) else {
        return;
    };
    let Some(menu) = menus.open() else {
        return;
    };
    let first = menus.first();
    world.trigger(MenuClosed {
        viewer,
        menu,
        origin,
    });
    if first != Some(menu)
        && let Ok(entity) = world.get_entity_mut(menu)
    {
        entity.despawn();
    }
}
