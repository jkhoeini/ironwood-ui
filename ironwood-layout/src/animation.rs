#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub enum Easing {
    Linear,
    EaseIn,
    EaseOut,
    #[default]
    EaseInOut,
    Spring { stiffness: f32, damping: f32 },
    CubicBezier(f32, f32, f32, f32),
}

impl Easing {
    pub fn evaluate(&self, t: f32) -> f32 {
        let t = t.clamp(0.0, 1.0);
        match self {
            Easing::Linear => t,
            Easing::EaseIn => t * t,
            Easing::EaseOut => t * (2.0 - t),
            Easing::EaseInOut => {
                if t < 0.5 {
                    2.0 * t * t
                } else {
                    -1.0 + (4.0 - 2.0 * t) * t
                }
            }
            Easing::Spring { stiffness, damping } => {
                if *stiffness <= 0.0 {
                    return t;
                }
                let omega = stiffness.sqrt();
                let zeta = damping / (2.0 * omega);
                if zeta < 1.0 {
                    let omega_d = omega * (1.0 - zeta * zeta).sqrt();
                    1.0 - (-zeta * omega * t).exp()
                        * ((zeta * omega / omega_d) * (omega_d * t).sin() + (omega_d * t).cos())
                } else {
                    1.0 - (1.0 + omega * t) * (-omega * t).exp()
                }
            }
            Easing::CubicBezier(x1, y1, x2, y2) => {
                cubic_bezier_y(t, *x1, *y1, *x2, *y2)
            }
        }
    }

    pub fn core_animation_name(&self) -> &'static str {
        match self {
            Easing::Linear => "linear",
            Easing::EaseIn => "easeIn",
            Easing::EaseOut => "easeOut",
            Easing::EaseInOut => "easeInOut",
            Easing::Spring { .. } => "spring",
            Easing::CubicBezier(..) => "cubicBezier",
        }
    }
}

fn cubic_bezier_y(t: f32, x1: f32, y1: f32, x2: f32, y2: f32) -> f32 {
    let mut lo = 0.0f32;
    let mut hi = 1.0f32;
    for _ in 0..16 {
        let mid = (lo + hi) / 2.0;
        let x = bezier_component(mid, x1, x2);
        if x < t {
            lo = mid;
        } else {
            hi = mid;
        }
    }
    let param = (lo + hi) / 2.0;
    bezier_component(param, y1, y2)
}

fn bezier_component(t: f32, p1: f32, p2: f32) -> f32 {
    let ct = 1.0 - t;
    3.0 * ct * ct * t * p1 + 3.0 * ct * t * t * p2 + t * t * t
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Animation {
    pub property: AnimProperty,
    pub duration_ms: u32,
    pub easing: Easing,
}

impl Animation {
    pub fn new(property: AnimProperty, duration_ms: u32) -> Self {
        Self {
            property,
            duration_ms,
            easing: Easing::default(),
        }
    }

    pub fn easing(mut self, easing: Easing) -> Self {
        self.easing = easing;
        self
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AnimProperty {
    Opacity,
    Position,
    Size,
    BackgroundColor,
    BorderColor,
    Transform,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Transition {
    Fade,
    SlideLeft,
    SlideRight,
    SlideUp,
    SlideDown,
    Scale,
}

impl Transition {
    pub fn duration_ms(&self) -> u32 {
        250
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn linear_easing() {
        assert!((Easing::Linear.evaluate(0.0) - 0.0).abs() < 0.001);
        assert!((Easing::Linear.evaluate(0.5) - 0.5).abs() < 0.001);
        assert!((Easing::Linear.evaluate(1.0) - 1.0).abs() < 0.001);
    }

    #[test]
    fn ease_in_starts_slow() {
        let v = Easing::EaseIn.evaluate(0.25);
        assert!(v < 0.25, "ease-in at 0.25 should be less than linear");
    }

    #[test]
    fn ease_out_starts_fast() {
        let v = Easing::EaseOut.evaluate(0.25);
        assert!(v > 0.25, "ease-out at 0.25 should be greater than linear");
    }

    #[test]
    fn ease_in_out_symmetric() {
        let v1 = Easing::EaseInOut.evaluate(0.25);
        let v2 = 1.0 - Easing::EaseInOut.evaluate(0.75);
        assert!((v1 - v2).abs() < 0.001);
    }

    #[test]
    fn easing_clamps_to_bounds() {
        assert!((Easing::Linear.evaluate(-0.5) - 0.0).abs() < 0.001);
        assert!((Easing::Linear.evaluate(1.5) - 1.0).abs() < 0.001);
    }

    #[test]
    fn cubic_bezier_endpoints() {
        let ease = Easing::CubicBezier(0.42, 0.0, 0.58, 1.0);
        assert!((ease.evaluate(0.0) - 0.0).abs() < 0.01);
        assert!((ease.evaluate(1.0) - 1.0).abs() < 0.01);
    }

    #[test]
    fn spring_converges() {
        let spring = Easing::Spring { stiffness: 100.0, damping: 10.0 };
        let v = spring.evaluate(1.0);
        assert!((v - 1.0).abs() < 0.1, "spring should converge near 1.0 at t=1.0");
    }

    #[test]
    fn spring_zero_stiffness_returns_linear() {
        let spring = Easing::Spring { stiffness: 0.0, damping: 5.0 };
        assert!((spring.evaluate(0.5) - 0.5).abs() < 0.001);
    }

    #[test]
    fn spring_negative_stiffness_returns_linear() {
        let spring = Easing::Spring { stiffness: -10.0, damping: 5.0 };
        assert!((spring.evaluate(0.5) - 0.5).abs() < 0.001);
    }

    #[test]
    fn animation_builder() {
        let anim = Animation::new(AnimProperty::Opacity, 300)
            .easing(Easing::EaseOut);
        assert_eq!(anim.property, AnimProperty::Opacity);
        assert_eq!(anim.duration_ms, 300);
        assert_eq!(anim.easing, Easing::EaseOut);
    }
}
