// Copyright 2022 System76 <info@system76.com>
// SPDX-License-Identifier: MPL-2.0

use crate::{Element, Renderer};
use iced::widget::scrollable::{Direction, Scrollable, Scrollbar};

/// gr08: libcosmic's scrollables scroll as gr08-shell's FastWheel
/// (`Scrollable::gr08_fast_wheel`): the navigation bar, the context drawer,
/// dialogs, and every app that builds one here.
pub fn vertical<'a, Message>(
    element: impl Into<Element<'a, Message>>,
) -> Scrollable<'a, Message, crate::Theme, Renderer> {
    iced::widget::scrollable(element).direction(Direction::Vertical(
        Scrollbar::new().width(8).scroller_width(8).padding(8),
    ))
    .gr08_fast_wheel(true)
}

pub fn horizontal<'a, Message>(
    element: impl Into<Element<'a, Message>>,
) -> Scrollable<'a, Message, crate::Theme, Renderer> {
    iced::widget::scrollable(element).direction(Direction::Horizontal(
        Scrollbar::new().width(8).scroller_width(8),
    ))
    .gr08_fast_wheel(true)
}
