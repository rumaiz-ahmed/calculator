use gpui::*;
mod button;
use button::{backspace_button, button, clear_button, equals_button, sign_button};

struct Calc {
    display: String,
}

const NUM: u32 = 0x444444;
const OP: u32 = 0xff9500;

impl Render for Calc {
    fn render(&mut self, _w: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {

struct Calc;

impl Render for Calc {
    fn render(&mut self, _w: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .size_full()
            .bg(rgb(0x1e1e1e))
            .text_color(rgb(0xffffff))
            .flex()
            .flex_col()
            .gap_2()
            .p_4()
            .child(
                div()
                    .flex_1()
                    .flex()
                    .items_end()
                    .justify_end()
                    .px_2()
                    .border_5()
                    .border_color(rgb(0x444444))
                    .rounded_lg()
                    .text_3xl()
                    .child(self.display.clone()),
            )
            .children([
                div().flex().gap_2().w_full().children([
                    clear_button(cx),
                    backspace_button(cx),
                    sign_button(cx),
                    button("÷", cx, OP),
                ]),
                div().flex().gap_2().w_full().children([
                    button("7", cx, NUM),
                    button("8", cx, NUM),
                    button("9", cx, NUM),
                    button("×", cx, OP),
                ]),
                div().flex().gap_2().w_full().children([
                    button("4", cx, NUM),
                    button("5", cx, NUM),
                    button("6", cx, NUM),
                    button("−", cx, OP),
                ]),
                div().flex().gap_2().w_full().children([
                    button("1", cx, NUM),
                    button("2", cx, NUM),
                    button("3", cx, NUM),
                    button("+", cx, OP),
                ]),
                div().flex().gap_2().w_full().children([
                    button("00", cx, NUM),
                    button("0", cx, NUM),
                    button(".", cx, NUM),
                    equals_button(cx),
                ]),
            ])
            .child("Hello")
    }
}

fn main() {
    Application::new().run(|cx: &mut App| {
        cx.open_window(
            WindowOptions {
                window_bounds: Some(WindowBounds::centered(size(px(360.), px(560.)), cx)),
                window_min_size: Some(size(px(300.), px(450.))),
                ..Default::default()
            },
            |_, cx| {
                cx.new(|_| Calc {
                    display: String::new(),
                })
            },
        )
        .unwrap();
        cx.open_window(WindowOptions::default(), |_, cx| cx.new(|_| Calc))
            .unwrap();
        cx.activate(true);
    });
}
