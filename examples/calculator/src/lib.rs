use ironwood_ui::prelude::*;

#[derive(Clone, Copy)]
pub enum Op {
    Add,
    Sub,
    Mul,
    Div,
}

pub fn calculator(cx: &Cx) -> ViewNode {
    let display_text = cx.signal("0".to_string());
    let accumulator = cx.signal(0.0f64);
    let pending_op = cx.signal(None::<Op>);
    let reset_on_next = cx.signal(false);

    let press_digit = move |d: char| {
        move || {
            if reset_on_next.get() {
                display_text.set(d.to_string());
                reset_on_next.set(false);
            } else {
                let current = display_text.get();
                if current == "0" && d != '.' {
                    display_text.set(d.to_string());
                } else {
                    display_text.set(format!("{current}{d}"));
                }
            }
        }
    };

    let press_op = move |op: Op| {
        move || {
            let val: f64 = display_text.get().parse().unwrap_or(0.0);
            if let Some(prev_op) = pending_op.get() {
                let acc = accumulator.get();
                let result = compute(acc, val, prev_op);
                accumulator.set(result);
                display_text.set(format_number(result));
            } else {
                accumulator.set(val);
            }
            pending_op.set(Some(op));
            reset_on_next.set(true);
        }
    };

    let press_equals = move || {
        let val: f64 = display_text.get().parse().unwrap_or(0.0);
        if let Some(op) = pending_op.get() {
            let acc = accumulator.get();
            let result = compute(acc, val, op);
            display_text.set(format_number(result));
            pending_op.set(None);
            accumulator.set(result);
            reset_on_next.set(true);
        }
    };

    let press_clear = move || {
        display_text.set("0".to_string());
        accumulator.set(0.0);
        pending_op.set(None);
        reset_on_next.set(false);
    };

    let display = cx.memo(move || display_text.get());

    cx.v_stack(vec![
        cx.text(display)
            .styled(|s| s.font_size(36.0).font_weight(300).padding(12.0).align_self(AlignSelf::End)),
        cx.divider(),
        cx.h_stack(vec![
            calc_btn(cx, "7", press_digit('7')),
            calc_btn(cx, "8", press_digit('8')),
            calc_btn(cx, "9", press_digit('9')),
            calc_btn(cx, "\u{00f7}", press_op(Op::Div)),
        ]).styled(|s| s.gap(1.0)),
        cx.h_stack(vec![
            calc_btn(cx, "4", press_digit('4')),
            calc_btn(cx, "5", press_digit('5')),
            calc_btn(cx, "6", press_digit('6')),
            calc_btn(cx, "\u{00d7}", press_op(Op::Mul)),
        ]).styled(|s| s.gap(1.0)),
        cx.h_stack(vec![
            calc_btn(cx, "1", press_digit('1')),
            calc_btn(cx, "2", press_digit('2')),
            calc_btn(cx, "3", press_digit('3')),
            calc_btn(cx, "\u{2212}", press_op(Op::Sub)),
        ]).styled(|s| s.gap(1.0)),
        cx.h_stack(vec![
            calc_btn(cx, "0", press_digit('0')),
            calc_btn(cx, ".", press_digit('.')),
            calc_btn(cx, "=", press_equals),
            calc_btn(cx, "+", press_op(Op::Add)),
        ]).styled(|s| s.gap(1.0)),
        cx.button("C", press_clear)
            .styled(|s| s.height(Val::Px(44.0))),
    ]).styled(|s| s.padding(16.0).padding_top(48.0).gap(1.0).flex_grow(1.0))
}

fn calc_btn(cx: &Cx, label: &str, action: impl Fn() + 'static) -> ViewNode {
    cx.button(label, action)
        .styled(|s| s.height(Val::Px(44.0)).flex_grow(1.0))
}

pub fn compute(a: f64, b: f64, op: Op) -> f64 {
    match op {
        Op::Add => a + b,
        Op::Sub => a - b,
        Op::Mul => a * b,
        Op::Div => {
            if b == 0.0 {
                f64::NAN
            } else {
                a / b
            }
        }
    }
}

pub fn format_number(n: f64) -> String {
    if n.is_nan() {
        "Error".to_string()
    } else if n == n.floor() && n.abs() < 1e15 {
        format!("{}", n as i64)
    } else {
        format!("{n}")
    }
}
