#[cfg(test)]
mod tests {
    mod transfn_tests {
        use libpower::transform::transfn::*;

        #[test]
        fn abc2ab_test() {
            assert_eq!(abc2ab(1.0, 0.0, 0.0), (1.0, 0.57735026));
            assert_eq!(abc2ab(0.0, 1.0, 0.0), (0.0, 1.1547005));
            assert_eq!(abc2ab(0.0, 0.0, 1.0), (0.0, 0.57735026));
        }

        #[test]
        fn ab2abc_test() {
            let (a, b, c) = ab2abc(1.0, 0.0);
            assert!((a - 1.0).abs() < 1e-6);
            assert!((b - (-0.5)).abs() < 1e-6);
            assert!((c - (-0.5)).abs() < 1e-6);
        }

        #[test]
        fn abc2ab2abc_test() {
            let (alpha, beta) = abc2ab(1.0, 0.0, 0.0);
            let (a, b, c) = ab2abc(alpha, beta);
            assert!((a - 1.0).abs() < 1e-6);
            assert!((b - (-0.5)).abs() < 1e-6);
            assert!((c - (-0.5)).abs() < 1e-6);
        }

        #[test]
        fn ab2dq_test_neutral() {
            let (d, q) = ab2dq(1.0, 0.0, 0.0);
            assert!((d - 1.0).abs() < 1e-6);
            assert!((q - 0.0).abs() < 1e-6);
        }

        #[test]
        fn ab2dq_test_90deg() {
            let (d, q) = ab2dq(1.0, 0.0, std::f32::consts::FRAC_PI_2);
            assert!((d - 0.0).abs() < 1e-6);
            assert!((q - (-1.0)).abs() < 1e-6);
        }

        #[test]
        fn ab2dq2ab_test() {
            let (alpha, beta) = ab2dq(1.0, 0.0, 0.0);
            let (alpha2, beta2) = dq2ab(alpha, beta, 0.0);
            assert!((alpha - alpha2).abs() < 1e-6);
            assert!((beta - beta2).abs() < 1e-6);
        }

        #[test]
        fn dq2ab_test() {
            let (alpha, beta) = dq2ab(1.0, 0.0, 0.0);
            assert!((alpha - 1.0).abs() < 1e-6);
            assert!((beta - 0.0).abs() < 1e-6);
        }
    }
}
