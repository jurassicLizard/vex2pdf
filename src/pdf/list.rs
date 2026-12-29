//! Numbered and bulleted lists that keep their markers across page breaks.

use genpdf::elements::LinearLayout;
use genpdf::error::Error;
use genpdf::render::Area;
use genpdf::style::Style;
use genpdf::{Context, Element, Mm, Position, RenderResult};

/// Distance between the left edge of the list and the content of its items, in millimeters
const INDENT: f64 = 10.0;
/// Distance between a marker and the content of its item, in millimeters
const MARKER_SPACE: f64 = 2.0;

/// A list with a marker in front of each item, either a dash or a consecutive number.
///
/// It replaces `OrderedList` and `UnorderedList` of genpdf and looks the same. Those lose the
/// marker of an item that does not fit on the current page and moves to the next one.
pub(super) struct List {
    layout: LinearLayout,
    /// Number of the next item, `None` for a list with dashes
    next_number: Option<usize>,
}

impl List {
    /// Creates a list that marks its items with dashes.
    pub(super) fn bulleted() -> Self {
        Self {
            layout: LinearLayout::vertical(),
            next_number: None,
        }
    }

    /// Creates a list that numbers its items, starting at 1.
    pub(super) fn numbered() -> Self {
        Self {
            layout: LinearLayout::vertical(),
            next_number: Some(1),
        }
    }

    /// Adds an item to the list.
    pub(super) fn push<E: Element + 'static>(&mut self, content: E) {
        let marker = match &mut self.next_number {
            Some(number) => {
                let marker = format!("{number}.");
                *number += 1;
                marker
            }
            None => "–".to_string(),
        };

        self.layout.push(ListItem {
            content,
            marker,
            marker_drawn: false,
        });
    }
}

impl Element for List {
    fn render(
        &mut self,
        context: &Context,
        area: Area<'_>,
        style: Style,
    ) -> Result<RenderResult, Error> {
        self.layout.render(context, area, style)
    }
}

/// An item of a [`List`]. It is rendered once per page it appears on.
struct ListItem<E: Element> {
    content: E,
    marker: String,
    marker_drawn: bool,
}

impl<E: Element> Element for ListItem<E> {
    fn render(
        &mut self,
        context: &Context,
        area: Area<'_>,
        style: Style,
    ) -> Result<RenderResult, Error> {
        let indent = Mm::from(INDENT);
        let mut content_area = area.clone();
        content_area.add_offset(Position::new(indent, 0));

        let mut result = self.content.render(context, content_area, style)?;
        result.size.width += indent;

        // The whole item moves to the next page if nothing of it was drawn on this one. The
        // marker has to wait for it, and must not count as drawn if there was no room for it.
        let moves_to_next_page = result.has_more && result.size.height == Mm::from(0.0);
        if !self.marker_drawn && !moves_to_next_page {
            let marker_width = style.str_width(&context.font_cache, &self.marker);
            self.marker_drawn = area.print_str(
                &context.font_cache,
                Position::new(indent - marker_width - Mm::from(MARKER_SPACE), 0),
                style,
                &self.marker,
            )?;
        }

        Ok(result)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::pdf::font_config::FontsDir;
    use genpdf::elements::Paragraph;
    use genpdf::Document;
    use std::cell::RefCell;
    use std::rc::Rc;

    /// What happened to an item on one page
    #[derive(Debug, Clone, Copy, PartialEq)]
    struct PageLog {
        content_drawn: bool,
        marker_drawn: bool,
    }

    /// Renders an item and logs the outcome for each page
    struct Probe {
        item: ListItem<Paragraph>,
        log: Rc<RefCell<Vec<PageLog>>>,
    }

    impl Element for Probe {
        fn render(
            &mut self,
            context: &Context,
            area: Area<'_>,
            style: Style,
        ) -> Result<RenderResult, Error> {
            let result = self.item.render(context, area, style)?;
            self.log.borrow_mut().push(PageLog {
                content_drawn: result.size.height > Mm::from(0.0),
                marker_drawn: self.item.marker_drawn,
            });
            Ok(result)
        }
    }

    #[test]
    fn test_marker_is_drawn_together_with_the_content() {
        // small pages, so that the items reach several page breaks
        let mut doc = Document::new(FontsDir::build().font_family);
        doc.set_paper_size((100, 50));

        let logs: Vec<_> = (1..=40)
            .map(|number| {
                let log = Rc::new(RefCell::new(Vec::new()));
                doc.push(Probe {
                    item: ListItem {
                        content: Paragraph::new("content"),
                        marker: format!("{number}."),
                        marker_drawn: false,
                    },
                    log: Rc::clone(&log),
                });
                log
            })
            .collect();

        doc.render(&mut Vec::new()).expect("Failed to render");

        for log in &logs {
            let log = log.borrow();
            for page in log.iter() {
                assert_eq!(page.content_drawn, page.marker_drawn);
            }
            assert!(log.last().unwrap().marker_drawn);
        }

        assert!(
            logs.iter().any(|log| log.borrow().len() > 1),
            "No item had to move to the next page"
        );
    }
}
