fn main() {
    println!("Calculator example — requires a platform backend to run.");
}

#[cfg(test)]
mod tests {
    use ironwood_ui::prelude::*;
    use example_calculator::{calculator, compute, format_number, Op};
    use ironwood_backend_mock::MockBackend;
    use std::rc::Rc;

    #[test]
    fn calculator_mounts() {
        ironwood_core::runtime::Runtime::reset();
        let backend = Rc::new(MockBackend::new());
        let cx = Cx::new(backend.clone(), ironwood_ui::ViewId::ROOT);
        let _root = calculator(&cx);

        let calls = backend.calls();
        let button_count = calls
            .iter()
            .filter(|c| {
                matches!(c, ironwood_backend_mock::RecordedCall::CreateView { tag, .. } if tag == "button")
            })
            .count();
        assert_eq!(button_count, 17, "16 grid buttons + C");
    }

    #[test]
    fn compute_basic() {
        assert_eq!(compute(2.0, 3.0, Op::Add), 5.0);
        assert_eq!(compute(9.0, 3.0, Op::Div), 3.0);
        assert!(compute(1.0, 0.0, Op::Div).is_nan());
    }

    #[test]
    fn format_number_cases() {
        assert_eq!(format_number(3.0), "3");
        assert_eq!(format_number(3.14), "3.14");
        assert_eq!(format_number(f64::NAN), "Error");
    }
}
