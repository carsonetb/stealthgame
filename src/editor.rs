use bevy::{
    feathers::{
        controls::{FeathersNumberInput, FeathersSelect, NumberInputValue, list_rows_from_strings},
        display::label,
        theme::ThemeBackgroundColor,
        tokens,
    },
    prelude::*,
};

pub fn editor() -> impl Scene {
    bsn! {
        Node {
            width: percent(20),
            height: percent(20),
            left: px(20),
            top: px(20),
            padding: px(8),
            align_items: AlignItems::Start,
            justify_content: JustifyContent::Start,
            display: Display::Flex,
            flex_direction: FlexDirection::Column,
            row_gap: px(8),
        }
        ThemeBackgroundColor(tokens::WINDOW_BG)
        Children [
            @label("Editor Goes Below:")
            --
            @FeathersSelect {
                @options: list_rows_from_strings([
                    "Bricks",
                    "Rocks",
                    "Example"
                ], Some(0)),
            }
            --
            @FeathersNumberInput
        ]
    }
}
