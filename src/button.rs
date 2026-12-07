use crate::{Calc, NUM, OP};
use gpui::*;

pub fn backspace_button(cx: &mut Context<Calc>) -> Stateful<Div> {
    div()
        .id("btn-backspace")
        .flex_1()
        .h_16()
        .flex()
        .items_center()
        .justify_center()
        .rounded_lg()
        .text_2xl()
        .bg(rgb(0x444444))
        .cursor_pointer()
        .hover(|s| s.bg(rgb(0x555555)))
        .child("⌫")
        .on_click(cx.listener(|this, _event, _window, cx| {
            this.display.pop();
            cx.notify();
        }))
}

pub fn clear_button(cx: &mut Context<Calc>) -> Stateful<Div> {
    div()
        .id("btn-clear")
        .flex_1()
        .h_16()
        .flex()
        .items_center()
        .justify_center()
        .rounded_lg()
        .text_2xl()
        .bg(rgb(0x444444))
        .cursor_pointer()
        .hover(|s| s.bg(rgb(0x555555)))
        .child("C")
        .on_click(cx.listener(|this, _event, _window, cx| {
            this.display.clear();
            cx.notify();
        }))
}

pub fn sign_button(cx: &mut Context<Calc>) -> Stateful<Div> {
    div()
        .id("btn-sign")
        .flex_1()
        .h_16()
        .flex()
        .items_center()
        .justify_center()
        .rounded_lg()
        .text_2xl()
        .bg(rgb(NUM))
        .cursor_pointer()
        .hover(|s| s.bg(rgb(0x555555)))
        .child("+/-")
        .on_click(cx.listener(|this, _event, _window, cx| {
            toggle_sign(&mut this.display);
            cx.notify();
        }))
}

pub fn equals_button(cx: &mut Context<Calc>) -> Stateful<Div> {
    div()
        .id("btn-equals")
        .flex_1()
        .h_16()
        .flex()
        .items_center()
        .justify_center()
        .rounded_lg()
        .text_2xl()
        .bg(rgb(OP))
        .cursor_pointer()
        .hover(|s| s.bg(rgb(0x555555)))
        .child("=")
        .on_click(cx.listener(|this, _event, _window, cx| {
            this.display = match evaluate(&this.display) {
                Some(result) => result.to_string(),
                None => "Error".into(),
            };
            cx.notify();
        }))
}

pub fn button(label: &'static str, cx: &mut Context<Calc>, bg: u32) -> Stateful<Div> {
    div()
        .id(SharedString::from(format!("btn-{label}")))
        .flex_1()
        .h_16()
        .flex()
        .items_center()
        .justify_center()
        .rounded_lg()
        .text_2xl()
        .bg(rgb(bg))
        .cursor_pointer()
        .hover(|s| s.bg(rgb(0x555555)))
        .child(label)
        .on_click(cx.listener(move |this, _event, _window, cx| {
            this.display.push_str(label);
            cx.notify();
        }))
}

pub fn evaluate(expr: &str) -> Option<f64> {
    let normalized: String = expr
        .chars()
        .map(|c| match c {
            '−' => '-',
            '×' => '*',
            '÷' => '/',
            c => c,
        })
        .collect();

    let (mut total, mut term, mut op) = (0.0, 0.0, '+');
    let mut num = String::new();

    // the extra '=' makes the last number get processed
    for c in normalized.chars().chain(['=']) {
        if c.is_ascii_digit() || c == '.' || (c == '-' && num.is_empty()) {
            num.push(c);
            continue;
        }

        if num.is_empty() {
            if matches!(c, '+' | '*' | '/' | '=') {
                op = c;
                continue;
            }
            return None;
        }

        let n: f64 = num.parse().ok()?;
        num.clear();

        match op {
            '+' => {
                total += term;
                term = n;
            }
            '-' => {
                total += term;
                term = -n;
            }
            '*' => term *= n,
            '/' => term /= n,
            _ => return None,
        }
        op = c;
    }

    Some(total + term).filter(|v: &f64| v.is_finite())
}

fn toggle_sign(display: &mut String) {
    let num_start = display
        .char_indices()
        .rev()
        .take_while(|(_, c)| c.is_ascii_digit() || *c == '.')
        .last()
        .map(|(i, _)| i);

    let Some(num_start) = num_start else {
        return;
    };

    let prefix = &display[..num_start];
    if let Some(sign @ ('-' | '−')) = prefix.chars().last() {
        let sign_start = prefix.len() - sign.len_utf8();
        let before = &prefix[..sign_start];
        let unary = before.is_empty()
            || before.ends_with(|c: char| matches!(c, '+' | '-' | '−' | '×' | '*' | '÷' | '/'));
        if unary {
            display.replace_range(sign_start..prefix.len(), "");
            return;
        }
    }

    display.insert(num_start, '−');
}

#[cfg(test)]
mod tests {
    use super::{evaluate, toggle_sign};

    #[test]
    fn evaluates_expressions() {
        assert_eq!(evaluate("1+2"), Some(3.0));
        assert_eq!(evaluate("5−3"), Some(2.0));
        assert_eq!(evaluate("5×3"), Some(15.0));
        assert_eq!(evaluate("8÷2"), Some(4.0));
        assert_eq!(evaluate("2+3×4"), Some(14.0));
        assert_eq!(evaluate("5-−3"), Some(8.0));
        assert_eq!(evaluate("5+"), Some(5.0));
        assert_eq!(evaluate("5÷0"), None);
        assert_eq!(evaluate(""), Some(0.0));
    }

    #[test]
    fn toggles_signs() {
        let mut d = String::from("5");
        toggle_sign(&mut d);
        assert_eq!(d, "−5");
        toggle_sign(&mut d);
        assert_eq!(d, "5");

        let mut d = String::from("2+5");
        toggle_sign(&mut d);
        assert_eq!(evaluate(&d), Some(-3.0));

        let mut d = String::from("2×5");
        toggle_sign(&mut d);
        assert_eq!(evaluate(&d), Some(-10.0));
    }
}
