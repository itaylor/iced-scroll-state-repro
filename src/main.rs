//! Minimal reproduction: a `scrollable`'s scroll offset is keyed by its
//! POSITION in the widget tree, NOT by its `.id(...)`.
//!
//! Swapping between two views whose scrollables sit at the same tree position
//! makes the second scrollable silently inherit the first's scroll offset —
//! even though the two scrollables have different `.id(...)`s and represent
//! completely different content.
//!
//! Steps to see the bug:
//!   1. The app starts on view "A" (rows "A — row 0", "A — row 1", ...).
//!   2. Scroll the list down (e.g. so "A — row 40" is near the top).
//!   3. Click "Show B".  ->  View "B" appears ALREADY SCROLLED to the same
//!      place, even though its scrollable has id "scroll_b" (not "scroll_a")
//!      and view B was never scrolled by the user.
//!   4. Toggle back and forth: the two distinct scrollables share one offset.
//!
//! Expected: each scrollable, identified by its own `.id(...)`, keeps its own
//! independent offset. Switching to a *different* scrollable (different id)
//! should NOT adopt the previous scrollable's offset.
//!
//! Workaround (tick the checkbox, then view B): wrapping view B's scrollable
//! in an extra `Column` changes the *widget type* at that tree position, so
//! iced stops reusing view A's scrollable state and B correctly starts at the
//! top. That this fixes it confirms the offset is keyed by tree-position +
//! widget-type, not by id.

use iced::widget::{Column, Container, Id, button, checkbox, column, container, row, scrollable, text};
use iced::{Element, Length, Size};

fn main() -> iced::Result {
    iced::application(App::default, App::update, App::view)
        .title("scrollable: .id() ignored for state identity (repro)")
        .window_size(Size::new(1180.0, 680.0))
        .centered()
        .run()
}

#[derive(Default)]
struct App {
    show_b: bool,
    workaround: bool,
    last_offset: f32,
}

#[derive(Debug, Clone)]
enum Message {
    Toggle,
    SetWorkaround(bool),
    Scrolled(scrollable::Viewport),
}

impl App {
    fn update(&mut self, message: Message) {
        match message {
            Message::Toggle => self.show_b = !self.show_b,
            Message::SetWorkaround(v) => self.workaround = v,
            Message::Scrolled(vp) => self.last_offset = vp.absolute_offset().y,
        }
    }

    fn view(&self) -> Element<'_, Message> {
        let (id, label) = if self.show_b {
            ("scroll_b", "B")
        } else {
            ("scroll_a", "A")
        };

        // 100 tall "card" rows with enough text that a wider scrollable shows
        // more content per row.
        let mut rows = Column::new().spacing(8).padding(8);
        for i in 0..100 {
            rows = rows.push(
                container(text(format!(
                    "{label} — row {i}  ·  the quick brown fox jumps over the lazy dog  (view {label})"
                )))
                .padding(10)
                .width(Length::Fill)
                .style(container::rounded_box),
            );
        }

        let list = scrollable(rows)
            // Each of the scrollables have a different id.
            // This seems like it should allow iced to track them as different scrollables, but it does not.
            .id(Id::new(id))
            .on_scroll(Message::Scrolled)
            .width(Length::FillPortion(3))
            .height(Length::Fill);

        // When the workaround is enabled AND we're showing B, wrap the
        // scrollable in an extra Column. This changes the widget *type* at the
        // outer tree position, so iced rebuilds the scrollable's state fresh
        // instead of reusing view A's.
        let list_slot: Element<Message> = if self.workaround && self.show_b {
            column![list]
                .width(Length::FillPortion(3))
                .height(Length::Fill)
                .into()
        } else {
            list.into()
        };

        let controls = row![
            button(text(if self.show_b { "Show A" } else { "Show B" }))
                .on_press(Message::Toggle),
            checkbox(self.workaround)
                .label("workaround: wrap B's scrollable in a Column")
                .on_toggle(Message::SetWorkaround),
        ]
        .spacing(12);

        let status = text(format!(
            "view: {label}    scrollable id: {id}    last on_scroll offset.y: {:.0}",
            self.last_offset
        ));

        // Static explanation panel, rendered to the RIGHT of the scrollable.
        // It is identical for views A and B, so it does not affect the diff —
        // only the scrollable at the row's first position aliases across views.
        let explanation = explanation()
        .padding(16)
        .width(Length::FillPortion(2))
        .height(Length::Fill)
        .style(container::rounded_box);

        column![
            controls,
            status,
            row![list_slot, explanation].spacing(16).height(Length::Fill),
        ]
        .spacing(10)
        .padding(12)
        .into()
    }
}

/// A wrapping paragraph of body text that fills the available width.
fn para<'a>(s: &'a str) -> Element<'a, Message> {
    text(s).width(Length::Fill).into()
}

fn explanation<'a>() -> Container<'a, Message> {
    container(
        scrollable(column![
            text("What this demonstrates").size(22),
            para(
                "The list on the left and the list you get after pressing \
                 \"Show B\" are TWO DIFFERENT scrollables, with two different \
                 ids (scroll_a and scroll_b). But iced stores a scrollable's \
                 scroll offset by its POSITION in the widget tree, not by its \
                 id — so the second one inherits the first one's offset.",
            ),
            text("Reproduce").size(18),
            para("1.  You start on view A (rows labelled \"A — row N\")."),
            para("2.  Scroll this list well down — e.g. until \"A — row 40\" is near the top."),
            para("3.  Click \"Show B\" (top-left)."),
            para(
                "4.  BUG: view B appears ALREADY scrolled to the same place, \
                 even though its scrollable has id scroll_b and you never \
                 scrolled it. Watch the \"offset.y\" readout above the list.",
            ),
            para(
                "Expected: B should start at the top (offset 0), because it is \
                 a different scrollable identified by a different id.",
            ),
            text("Workaround").size(18),
            para(
                "Tick the checkbox, then press \"Show B\". With it on, view B \
                 wraps its scrollable in an extra Column, so the widget TYPE \
                 at that tree position changes (Column vs scrollable). iced \
                 then builds fresh state and B correctly starts at the top — \
                 confirming the offset is keyed by tree-position + widget-type, \
                 not by id.",
            ),
        ]
        .spacing(12))
        .height(Length::Fill),
    )
}
