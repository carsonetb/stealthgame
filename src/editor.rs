use bevy::{
    feathers::{
        containers::{
            group, group_body, group_header, pane, pane_body, pane_header, subpane, subpane_body,
            subpane_header,
        },
        controls::{
            FeathersButton, FeathersCheckbox, FeathersNumberInput, FeathersSelect, HardLimit,
            NumberInputValue, OptionIndex, list_rows_from_strings,
        },
        display::{caption, label},
        theme::ThemeBackgroundColor,
        tokens,
    },
    prelude::*,
    ui::{Checked, Selected},
    ui_widgets::{Activate, ValueChange, checkbox_self_update},
};
use tiles::prelude::*;

use crate::engine::tilemap::{TileMap, TilemapDB};

macro_rules! widget_names {
    ($($Name:ident),* $(,)?) => {
        $(
            #[derive(Component, Default, Debug, Clone, Copy)]
            pub struct $Name;
        )*
    };
}

widget_names!(
    TilesetSelection,
    EditorLayerInput,
    AutotileCheckbox,
    PhysicsCheckbox,
    TilemapTileInput,
);

#[derive(Resource, Debug, Clone)]
pub struct EditorState {
    pub tilemap_layer: i32,
    pub tilemap_selection: String,
    pub tilemap_autotile: bool,
    pub tilemap_physics: bool,
    pub tilemap_clear: bool,
    pub tilemap_fill: bool,
    pub tilemap_tile: UVec2,
}

impl Default for EditorState {
    fn default() -> Self {
        Self {
            tilemap_layer: 0,
            tilemap_selection: "tileset/bricks.png".into(),
            tilemap_autotile: true,
            tilemap_physics: true,
            tilemap_clear: false,
            tilemap_fill: false,
            tilemap_tile: UVec2::ZERO,
        }
    }
}

const ATLASES: &[&str] = &[
    "tileset/bricks.png",
    "tileset/example.png",
    "tileset/rocks.png",
];

pub fn editor() -> impl Scene {
    bsn! {
        Node {
            width: percent(100),
            height: percent(100),
            padding: px(20),
        }
        Children [
            Node {
                height: percent(100),
                padding: px(8),
                align_items: AlignItems::Start,
                justify_content: JustifyContent::Start,
                display: Display::Flex,
                flex_direction: FlexDirection::Column,
                row_gap: px(8),
            }
            ThemeBackgroundColor(tokens::WINDOW_BG)
            Children [
                @pane() Children [
                    @pane_header() Children [
                        @caption("Level editor")
                    ]
                    --
                    @pane_body() Children [
                        @tilemap_editor()
                    ]
                ]
            ]
        ]
    }
}

fn tilemap_editor() -> impl Scene {
    bsn! {
        @subpane() Children [
            @subpane_header() Children [
                @caption("Tilemaps")
            ]
            --
            @subpane_body()
            Children [
                @horizontal()
                Children [
                    @label("Layer: ")
                    --
                    EditorLayerInput
                    @FeathersNumberInput
                    NumberInputValue::I32(0)
                    Node {
                        width: px(60.0),
                    }
                    on(|
                        change: On<ValueChange<i32>>,
                        mut commands: Commands,
                        mut state: ResMut<EditorState>,
                        tilemap_db: Res<TilemapDB>,
                        q_tilemap: Query<&TileMap>,
                        q_physics: Query<Entity, With<PhysicsCheckbox>>,
                        q_autotile: Query<Entity, With<AutotileCheckbox>>,
                        q_selection: Query<Entity, With<TilesetSelection>>,
                        q_children: Query<&Children>,
                        q_option: Query<&OptionIndex>,
                    | {
                        if state.tilemap_layer == change.value {
                            return;
                        }
                        state.tilemap_layer = change.value;
                        if let Some(entity) = tilemap_db.tilemaps.get(&state.tilemap_layer) {
                            let tilemap = q_tilemap.get(*entity).unwrap();

                            state.tilemap_physics = tilemap.physics;
                            state.tilemap_autotile = tilemap.autotile;
                            state.tilemap_selection = tilemap.selected_texture.clone();

                            let mut checkbox = commands.entity(q_physics.single().unwrap());
                            if tilemap.physics {
                                checkbox.insert(Checked);
                            } else {
                                checkbox.remove::<Checked>();
                            }

                            let mut checkbox = commands.entity(q_autotile.single().unwrap());
                            if tilemap.autotile {
                                checkbox.insert(Checked);
                            } else {
                                checkbox.remove::<Checked>();
                            }

                            let mut selection = q_selection.single().unwrap();
                            let index = ATLASES.iter().position(|&s| s == &tilemap.selected_texture).unwrap();
                            println!("{}", tilemap.selected_texture);
                            set_select_index(&mut commands, selection, index, &q_children, &q_option);
                        }
                    })
                ]
                --
                @horizontal()
                Children [
                    @label("TileSet: ")
                    --
                    TilesetSelection
                    @FeathersSelect {
                        @options: list_rows_from_strings(ATLASES, Some(0)),
                    }
                    on(|change: On<ValueChange<Entity>>, q_index: Query<&OptionIndex>, mut editor: ResMut<EditorState>| {
                        editor.tilemap_selection = ATLASES[q_index.get(change.value).unwrap().0].into();
                    })
                ]
                --
                AutotileCheckbox
                @checkbox("Autotile")
                on(checkbox_self_update)
                on(|change: On<ValueChange<bool>>, mut commands: Commands, mut state: ResMut<EditorState>, mut q_tile_input: Query<&mut Node, With<TilemapTileInput>>| {
                    state.tilemap_autotile = change.value;
                    q_tile_input.single_mut().unwrap().display = if state.tilemap_autotile {
                        Display::None
                    } else {
                        Display::Flex
                    };
                })
                --
                Node {
                    display: Display::None,
                    flex_direction: FlexDirection::Column,
                    row_gap: px(6),
                    align_items: AlignItems::Start,
                    justify_content: JustifyContent::SpaceBetween,
                }
                TilemapTileInput
                Children [
                    @horizontal() Children [
                        @label("Tile ID X: ")
                        --
                        @FeathersNumberInput
                        NumberInputValue::I32(0)
                        HardLimit::i32(0..=i32::MAX)
                        Node {
                            width: px(60.0),
                        }
                        on(|change: On<ValueChange<i32>>, mut editor: ResMut<EditorState>| {
                            editor.tilemap_tile.x = change.value as u32;
                        })
                    ]
                    --
                    @horizontal() Children [
                        @label("Tile ID Y: ")
                        --
                        @FeathersNumberInput
                        NumberInputValue::I32(0)
                        HardLimit::i32(0..=i32::MAX)
                        Node {
                            width: px(60.0),
                        }
                        on(|change: On<ValueChange<i32>>, mut editor: ResMut<EditorState>| {
                            editor.tilemap_tile.y = change.value as u32;
                        })
                    ]
                ]
                --
                PhysicsCheckbox
                @checkbox("Physics")
                on(checkbox_self_update)
                on(|change: On<ValueChange<bool>>, mut state: ResMut<EditorState>| {
                    state.tilemap_physics = change.value;
                })
                --
                @FeathersButton {
                    @caption: bsn! { @caption("Clear") }
                }
                Node {
                    flex_grow: 1.0,
                }
                on(|activate: On<Activate>, mut state: ResMut<EditorState>| {
                    state.tilemap_clear = true;
                })
                --
                @FeathersButton {
                    @caption: bsn! { @caption("Fill") }
                }
                Node {
                    flex_grow: 1.0,
                }
                on(|activate: On<Activate>, mut state: ResMut<EditorState>| {
                    state.tilemap_fill = true;
                })
            ]
        ]
    }
}

fn checkbox(cap: &str) -> impl Scene {
    bsn! {
        @FeathersCheckbox {
            @caption: bsn! { @caption(cap) }
        }
        Checked
    }
}

fn horizontal() -> impl Scene {
    bsn! {
        Node {
            display: Display::Flex,
            flex_direction: FlexDirection::Row,
            column_gap: px(6),
            align_items: AlignItems::Start,
            justify_content: JustifyContent::SpaceBetween,
        }
    }
}

pub fn set_select_index(
    commands: &mut Commands,
    select_entity: Entity,
    target_index: usize,
    q_children: &Query<&Children>,
    q_option: &Query<&OptionIndex>,
) {
    for descendant in q_children.iter_descendants(select_entity) {
        if let Ok(opt) = q_option.get(descendant) {
            if opt.0 == target_index {
                commands.entity(descendant).insert(Selected);
            } else {
                commands.entity(descendant).remove::<Selected>();
            }
        }
    }
}
