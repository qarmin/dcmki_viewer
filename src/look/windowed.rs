use zelazo::{
    app::{Element, ViewCx},
    ir::{Dimension, FlexDirection, LayoutStyle, Overflow, Role, Size},
};

/// Rows beyond the visible ones that are built on each side, so a quick scroll shows no gap.
const OVERSCAN_PX: f32 = 200.0;
/// What is assumed of the height of the list before its first layout tells.
const FIRST_VIEWPORT: f32 = 1200.0;

/// A scrolling list of rows of different heights of which only the visible ones are built (`zelazo_widgets::virtual_list`
/// takes rows of one height): spacers above and below stand for the rows that are left out.
pub fn windowed<Msg: 'static>(
    cx: &ViewCx,
    key: &str,
    name: &str,
    heights: &[f32],
    row: impl Fn(usize) -> Element<Msg>,
) -> Element<Msg> {
    let scroll = cx.scroll(key).y as f32;
    let viewport = cx.viewport(key).map_or(FIRST_VIEWPORT, |size| size.height);
    let from = scroll - OVERSCAN_PX;
    let to = scroll + viewport + OVERSCAN_PX;
    let (mut top, mut first, mut last) = (0.0_f32, None, 0);
    let mut before = 0.0_f32;
    for (index, height) in heights.iter().enumerate() {
        let bottom = top + height;
        if bottom >= from && top <= to {
            if first.is_none() {
                first = Some(index);
                before = top;
            }
            last = index + 1;
        }
        top = bottom;
    }
    let total = top;
    let first = first.unwrap_or(0);
    let shown: f32 = heights.get(first..last).map_or(0.0, |rows| rows.iter().sum());
    let spacer = |name: String, height: f32| {
        Element::container(name).layout(LayoutStyle {
            size: Size {
                width: Dimension::Percent(100.0),
                height: Dimension::Px(height.max(0.0)),
            },
            shrink: 0.0,
            ..LayoutStyle::default()
        })
    };
    let rows = (first..last).map(row);
    Element::new(key.to_owned(), Role::List)
        .named(name.to_owned())
        .layout(LayoutStyle {
            direction: FlexDirection::Column,
            grow: 1.0,
            basis: Dimension::Px(0.0),
            min_size: Size {
                width: Dimension::Px(0.0),
                height: Dimension::Px(0.0),
            },
            overflow_x: Overflow::Clip,
            overflow_y: Overflow::Scroll,
            ..LayoutStyle::default()
        })
        .child(spacer(format!("{key}-before"), before))
        .with_children(rows)
        .child(spacer(format!("{key}-after"), total - before - shown))
}
