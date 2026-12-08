#[cfg(test)]
mod tests {
    use libpower::transform::transfn::*;

    #[test]
    fn abc2ab_test() {
        assert_eq!(abc2ab(0.0, 0.87, -0.87), (0.0, 1.0));
        assert_eq!(abc2ab(0.1, 0.81, -0.91), (0.1, 1.0));
        assert_eq!(abc2ab(1.0, -0.44, -0.56), (1.0, 0.07));
        assert_eq!(abc2ab(0.04, -0.89, 0.84), (0.04, -1.0));
        assert_eq!(abc2ab(-1.0, 0.57, 0.42), (-1.0, 0.09));
        assert_eq!(abc2ab(-0.08, 0.90, -0.82), (-0.08, 1.0));
    }

    #[test]
    fn ab2abc_test() {
        assert_eq!(ab2abc(0.0, 1.0), (0.0, 0.87, -0.87));
        assert_eq!(ab2abc(0.1, 1.0), (0.1, 0.81, -0.91));
        assert_eq!(ab2abc(1.0, 0.07), (1.0, -0.44, -0.56));
        assert_eq!(ab2abc(0.04, -1.0), (0.04, -0.89, 0.84));
        assert_eq!(ab2abc(-1.0, 0.09), (-1.0, 0.57, 0.42));
        assert_eq!(ab2abc(-0.08, 1.0), (-0.08, 0.90, -0.82));
    }

    #[test]
    fn abc2ab2abc_test() {
        let (alpha, beta) = abc2ab(1.0, -0.44, -0.56);
        let (a, b, c) = ab2abc(alpha, beta);
        assert!((a - 1.0).abs() < 1e-3);
        assert!((b - (-0.44)).abs() < 1e-3);
        assert!((c - (-0.56)).abs() < 1e-3);
    }

    #[test]
    fn ab2dq_test_neutral() {
        let (d, q) = ab2dq(1.0, 0.0, 0.0);
        assert!((d - 1.0).abs() < 1e-3);
        assert!((q - 0.0).abs() < 1e-3);
    }

    #[test]
    fn ab2dq_test_90deg() {
        let (d, q) = ab2dq(1.0, 0.0, std::f32::consts::FRAC_PI_2);
        assert!((d - 0.0).abs() < 1e-3);
        assert!((q - (-1.0)).abs() < 1e-3);
    }

    #[test]
    fn ab2dq2ab_test() {
        let (alpha, beta) = ab2dq(1.0, 0.0, 0.0);
        let (alpha2, beta2) = dq2ab(alpha, beta, 0.0);
        assert!((alpha - alpha2).abs() < 1e-3);
        assert!((beta - beta2).abs() < 1e-3);
    }

    #[test]
    fn dq2ab_test() {
        let (alpha, beta) = dq2ab(1.0, 0.0, 0.0);
        assert!((alpha - 1.0).abs() < 1e-3);
        assert!((beta - 0.0).abs() < 1e-3);
    }
}
