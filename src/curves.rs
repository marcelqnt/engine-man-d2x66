use lotus_extra::math::PiecewiseLinearFunction;

pub struct Curves {
    pub m_max_throttle: PiecewiseLinearFunction,
    pub m_min_throttle: PiecewiseLinearFunction,
    pub m_off: PiecewiseLinearFunction,
    pub m_turbofactor_rpm: PiecewiseLinearFunction,
    pub m_turbofactor_throttle: PiecewiseLinearFunction,
    pub m_m_factor_turbo: PiecewiseLinearFunction,
}

impl Default for Curves {
    fn default() -> Self {
        Self {
            m_max_throttle: PiecewiseLinearFunction::new(vec![
                (50.0, 0.0),
                (150.0, 500.0),
                (300.0, 1100.0),
                (600.0, 1350.0),
                (1000.0, 1550.0),
                (1400.0, 1360.0),
                (1750.0, 917.0),
                (1900.0, 730.0),
                (2039.0, 0.0),
            ]),
            m_min_throttle: PiecewiseLinearFunction::new(vec![
                (50.0, 0.0),
                (150.0, 300.0),
                (300.0, 250.0),
                (553.0, 0.0),
                (680.0, -100.0),
                (1000.0, -300.0),
                (2500.0, -350.0),
            ]),
            m_off: PiecewiseLinearFunction::new(vec![(0.0, -140.0), (2500.0, -350.0)]),
            m_turbofactor_rpm: PiecewiseLinearFunction::new(vec![
                (0.0, 0.0),
                (500.0, 0.5),
                (1200.0, 0.7),
                (1600.0, 0.9),
                (2000.0, 1.0),
            ]),
            m_turbofactor_throttle: PiecewiseLinearFunction::new(vec![(0.0, 0.5), (1.0, 1.0)]),
            m_m_factor_turbo: PiecewiseLinearFunction::new(vec![
                (0.0, 1.0),
                (70.0, 1.0),
                (90.0, 1.3),
                (100.0, 1.4),
            ]),
        }
    }
}
