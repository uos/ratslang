//! Additional physical dimensions and their literal spellings.
use crate::*;
use uom::si::{
    ISQ, SI,
    acceleration::meter_per_second_squared,
    angle::{degree, radian},
    angular_velocity::{
        degree_per_second, radian_per_second, revolution_per_minute, revolution_per_second,
    },
    force::newton,
    frequency::hertz,
    moment_of_inertia::kilogram_square_meter,
    torque::newton_meter,
    velocity::meter_per_second,
};
use uom::typenum::{N1, N2, P1, P2, Z0};

/// Kind of [`RotationalStiffness`]. Keeps N·m/rad apart from torque and energy,
/// which share its SI dimension because uom treats radians as dimensionless.
pub trait RotationalStiffnessKind: uom::Kind {}
/// Kind of [`RotationalDamping`]. Keeps N·m·s/rad apart from angular momentum
/// and action, which share its SI dimension.
pub trait RotationalDampingKind: uom::Kind {}
/// Kind of [`LinearStiffness`]. Keeps N/m apart from surface tension and other
/// quantities of dimension kg·s⁻².
pub trait LinearStiffnessKind: uom::Kind {}

/// Rotational (torsional) stiffness in N·m/rad, a uom quantity with its own kind.
///
/// uom names no such quantity, and the dimensionally equal [`Torque`] or energy would
/// let a stiffness pass as a torque. The value is stored in SI base units: read it
/// with `.value` or [`SiQuantity::si_value`] (N·m/rad) and build one with
/// [`SiQuantity::from_si_value`]. Multiplying by an [`Angle`] yields a torque-dimension
/// quantity that converts into [`Torque`] with `.into()`.
pub type RotationalStiffness =
    uom::si::Quantity<ISQ<P2, P1, N2, Z0, Z0, Z0, Z0, dyn RotationalStiffnessKind>, SI<f64>, f64>;
/// Rotational (viscous) damping in N·m·s/rad, a uom quantity with its own kind.
///
/// Multiplying by an [`AngularVelocity`] yields a torque-dimension quantity. See
/// [`RotationalStiffness`] for construction and access.
pub type RotationalDamping =
    uom::si::Quantity<ISQ<P2, P1, N1, Z0, Z0, Z0, Z0, dyn RotationalDampingKind>, SI<f64>, f64>;
/// Linear (spring) stiffness in N/m, a uom quantity with its own kind.
///
/// Multiplying by a [`Length`] yields a force-dimension quantity. See
/// [`RotationalStiffness`] for construction and access.
pub type LinearStiffness =
    uom::si::Quantity<ISQ<Z0, P1, N2, Z0, Z0, Z0, Z0, dyn LinearStiffnessKind>, SI<f64>, f64>;

/// Conversion between an `f64` uom quantity and its value in SI base units.
///
/// Implemented for every `uom::si` `f64` quantity, including Ratslang's
/// [`RotationalStiffness`], [`RotationalDamping`] and [`LinearStiffness`], which
/// have no uom units to pass to `new`/`get`.
///
/// ```
/// use ratslang::{Angle, RotationalStiffness, SiQuantity, Torque, newton_meter, radian};
/// let stiffness = RotationalStiffness::from_si_value(2.0); // N·m/rad
/// let torque: Torque = (stiffness * Angle::new::<radian>(0.5)).into();
/// assert_eq!(torque.get::<newton_meter>(), 1.0);
/// assert_eq!(stiffness.si_value(), 2.0);
/// ```
pub trait SiQuantity {
    /// Builds the quantity from its value in SI base units.
    fn from_si_value(value: f64) -> Self;
    /// The value in SI base units.
    fn si_value(&self) -> f64;
}
impl<D: uom::si::Dimension + ?Sized> SiQuantity for uom::si::Quantity<D, SI<f64>, f64> {
    fn from_si_value(value: f64) -> Self {
        Self {
            dimension: std::marker::PhantomData,
            units: std::marker::PhantomData,
            value,
        }
    }
    fn si_value(&self) -> f64 {
        self.value
    }
}

pub(crate) fn parse<'a>(lex: &mut Lexer<'a, Token<'a>>) -> Option<UnitVal> {
    let (value, unit) = split_num_unit(lex.slice())?;
    Some(match unit {
        "gram" | "grams" | "g" => UnitVal::MassVal(Mass::new::<kilogram>(value * 1e-3)),
        "kilogram" | "kilograms" | "kg" => UnitVal::MassVal(Mass::new::<kilogram>(value)),
        "tonne" | "tonnes" | "metric_ton" | "t" => {
            UnitVal::MassVal(Mass::new::<kilogram>(value * 1e3))
        }
        "lb" | "pound" | "pounds" => UnitVal::MassVal(Mass::new::<pound>(value)),
        "oz" | "ounce" | "ounces" => UnitVal::MassVal(Mass::new::<ounce>(value)),
        "yg" => UnitVal::MassVal(Mass::new::<kilogram>(value * 1e-27)),
        "zg" => UnitVal::MassVal(Mass::new::<kilogram>(value * 1e-24)),
        "ag" => UnitVal::MassVal(Mass::new::<kilogram>(value * 1e-21)),
        "fg" => UnitVal::MassVal(Mass::new::<kilogram>(value * 1e-18)),
        "pg" => UnitVal::MassVal(Mass::new::<kilogram>(value * 1e-15)),
        "ng" | "nanogram" | "nanograms" => UnitVal::MassVal(Mass::new::<kilogram>(value * 1e-12)),
        "ug" | "microgram" | "micrograms" => UnitVal::MassVal(Mass::new::<kilogram>(value * 1e-09)),
        "µg" => UnitVal::MassVal(Mass::new::<kilogram>(value * 1e-09)),
        "μg" => UnitVal::MassVal(Mass::new::<kilogram>(value * 1e-09)),
        "mg" | "milligram" | "milligrams" => UnitVal::MassVal(Mass::new::<kilogram>(value * 1e-06)),
        "cg" => UnitVal::MassVal(Mass::new::<kilogram>(value * 1e-05)),
        "dg" => UnitVal::MassVal(Mass::new::<kilogram>(value * 0.0001)),
        "dag" => UnitVal::MassVal(Mass::new::<kilogram>(value * 0.01)),
        "hg" => UnitVal::MassVal(Mass::new::<kilogram>(value * 0.1)),
        "Mg" => UnitVal::MassVal(Mass::new::<kilogram>(value * 1000.0)),
        "Gg" => UnitVal::MassVal(Mass::new::<kilogram>(value * 1000000.0)),
        "Tg" => UnitVal::MassVal(Mass::new::<kilogram>(value * 1000000000.0)),
        "Pg" => UnitVal::MassVal(Mass::new::<kilogram>(value * 1000000000000.0)),
        "Eg" => UnitVal::MassVal(Mass::new::<kilogram>(value * 1000000000000000.0)),
        "Zg" => UnitVal::MassVal(Mass::new::<kilogram>(value * 1e+18)),
        "Yg" => UnitVal::MassVal(Mass::new::<kilogram>(value * 1e+21)),
        "deg" => UnitVal::AngleVal(Angle::new::<degree>(value)),
        "rad" => UnitVal::AngleVal(Angle::new::<radian>(value)),
        "mrad" => UnitVal::AngleVal(Angle::new::<radian>(value * 1e-3)),
        "urad" | "µrad" => UnitVal::AngleVal(Angle::new::<radian>(value * 1e-6)),
        "Hz" => UnitVal::FrequencyVal(Frequency::new::<hertz>(value)),
        "mHz" => UnitVal::FrequencyVal(Frequency::new::<hertz>(value * 1e-3)),
        "kHz" => UnitVal::FrequencyVal(Frequency::new::<hertz>(value * 1e3)),
        "MHz" => UnitVal::FrequencyVal(Frequency::new::<hertz>(value * 1e6)),
        "GHz" => UnitVal::FrequencyVal(Frequency::new::<hertz>(value * 1e9)),
        "m/s" => UnitVal::VelocityVal(Velocity::new::<meter_per_second>(value)),
        "cm/s" => UnitVal::VelocityVal(Velocity::new::<meter_per_second>(value * 1e-2)),
        "mm/s" => UnitVal::VelocityVal(Velocity::new::<meter_per_second>(value * 1e-3)),
        "km/h" => UnitVal::VelocityVal(Velocity::new::<meter_per_second>(value / 3.6)),
        "m/s2" | "m/s^2" => {
            UnitVal::AccelerationVal(Acceleration::new::<meter_per_second_squared>(value))
        }
        "cm/s2" | "cm/s^2" => {
            UnitVal::AccelerationVal(Acceleration::new::<meter_per_second_squared>(value * 1e-2))
        }
        "mm/s2" | "mm/s^2" => {
            UnitVal::AccelerationVal(Acceleration::new::<meter_per_second_squared>(value * 1e-3))
        }
        "rad/s" => UnitVal::AngularVelocityVal(AngularVelocity::new::<radian_per_second>(value)),
        "deg/s" => UnitVal::AngularVelocityVal(AngularVelocity::new::<degree_per_second>(value)),
        "rpm" => UnitVal::AngularVelocityVal(AngularVelocity::new::<revolution_per_minute>(value)),
        "rev/s" => {
            UnitVal::AngularVelocityVal(AngularVelocity::new::<revolution_per_second>(value))
        }
        "mN" => UnitVal::ForceVal(Force::new::<newton>(value * 1e-3)),
        "N" => UnitVal::ForceVal(Force::new::<newton>(value)),
        "kN" => UnitVal::ForceVal(Force::new::<newton>(value * 1e3)),
        "mNm" | "mN*m" => UnitVal::TorqueVal(Torque::new::<newton_meter>(value * 1e-3)),
        "Nm" | "N*m" => UnitVal::TorqueVal(Torque::new::<newton_meter>(value)),
        "kNm" | "kN*m" => UnitVal::TorqueVal(Torque::new::<newton_meter>(value * 1e3)),
        "mNm/rad" | "mN*m/rad" => {
            UnitVal::RotationalStiffnessVal(RotationalStiffness::from_si_value(value * 1e-3))
        }
        "Nm/rad" | "N*m/rad" => {
            UnitVal::RotationalStiffnessVal(RotationalStiffness::from_si_value(value))
        }
        "kNm/rad" | "kN*m/rad" => {
            UnitVal::RotationalStiffnessVal(RotationalStiffness::from_si_value(value * 1e3))
        }
        "mNms/rad" | "mN*m*s/rad" => {
            UnitVal::RotationalDampingVal(RotationalDamping::from_si_value(value * 1e-3))
        }
        "Nms/rad" | "N*m*s/rad" => {
            UnitVal::RotationalDampingVal(RotationalDamping::from_si_value(value))
        }
        "kNms/rad" | "kN*m*s/rad" => {
            UnitVal::RotationalDampingVal(RotationalDamping::from_si_value(value * 1e3))
        }
        "N/m" => UnitVal::LinearStiffnessVal(LinearStiffness::from_si_value(value)),
        "N/mm" | "kN/m" => UnitVal::LinearStiffnessVal(LinearStiffness::from_si_value(value * 1e3)),
        "kgm2" | "kgm^2" | "kg*m2" | "kg*m^2" => {
            UnitVal::MomentOfInertiaVal(MomentOfInertia::new::<kilogram_square_meter>(value))
        }
        _ => return None,
    })
}
impl UnitVal {
    /// Builds a value of `unit` from its value in SI base units.
    pub fn from_si_value(unit: Unit, value: f64) -> Self {
        match unit {
            Unit::Mass => Self::MassVal(SiQuantity::from_si_value(value)),
            Unit::Length => Self::LengthVal(SiQuantity::from_si_value(value)),
            Unit::Time => Self::TimeVal(SiQuantity::from_si_value(value)),
            Unit::Angle => Self::AngleVal(SiQuantity::from_si_value(value)),
            Unit::Frequency => Self::FrequencyVal(SiQuantity::from_si_value(value)),
            Unit::Velocity => Self::VelocityVal(SiQuantity::from_si_value(value)),
            Unit::Acceleration => Self::AccelerationVal(SiQuantity::from_si_value(value)),
            Unit::AngularVelocity => Self::AngularVelocityVal(SiQuantity::from_si_value(value)),
            Unit::Force => Self::ForceVal(SiQuantity::from_si_value(value)),
            Unit::Torque => Self::TorqueVal(SiQuantity::from_si_value(value)),
            Unit::RotationalStiffness => {
                Self::RotationalStiffnessVal(SiQuantity::from_si_value(value))
            }
            Unit::RotationalDamping => Self::RotationalDampingVal(SiQuantity::from_si_value(value)),
            Unit::LinearStiffness => Self::LinearStiffnessVal(SiQuantity::from_si_value(value)),
            Unit::MomentOfInertia => Self::MomentOfInertiaVal(SiQuantity::from_si_value(value)),
        }
    }
    /// Value in SI base units, retaining dimension separately via `unit()`.
    pub fn si_value(&self) -> f64 {
        match self {
            Self::MassVal(v) => v.get::<kilogram>(),
            Self::LengthVal(v) => v.get::<meter>(),
            Self::TimeVal(v) => v.get::<second>(),
            Self::AngleVal(v) => v.get::<radian>(),
            Self::FrequencyVal(v) => v.get::<hertz>(),
            Self::VelocityVal(v) => v.get::<meter_per_second>(),
            Self::AccelerationVal(v) => v.get::<meter_per_second_squared>(),
            Self::AngularVelocityVal(v) => v.get::<radian_per_second>(),
            Self::ForceVal(v) => v.get::<newton>(),
            Self::TorqueVal(v) => v.get::<newton_meter>(),
            Self::RotationalStiffnessVal(v) => v.value,
            Self::RotationalDampingVal(v) => v.value,
            Self::LinearStiffnessVal(v) => v.value,
            Self::MomentOfInertiaVal(v) => v.get::<kilogram_square_meter>(),
        }
    }
    pub fn as_mass(&self) -> Option<Mass> {
        if let Self::MassVal(value) = self {
            Some(*value)
        } else {
            None
        }
    }
    pub fn as_angle(&self) -> Option<Angle> {
        if let Self::AngleVal(v) = self {
            Some(*v)
        } else {
            None
        }
    }
    pub fn as_frequency(&self) -> Option<Frequency> {
        if let Self::FrequencyVal(v) = self {
            Some(*v)
        } else {
            None
        }
    }
    pub fn as_velocity(&self) -> Option<Velocity> {
        if let Self::VelocityVal(v) = self {
            Some(*v)
        } else {
            None
        }
    }
    pub fn as_acceleration(&self) -> Option<Acceleration> {
        if let Self::AccelerationVal(v) = self {
            Some(*v)
        } else {
            None
        }
    }
    pub fn as_angular_velocity(&self) -> Option<AngularVelocity> {
        if let Self::AngularVelocityVal(v) = self {
            Some(*v)
        } else {
            None
        }
    }
    pub fn as_force(&self) -> Option<Force> {
        if let Self::ForceVal(v) = self {
            Some(*v)
        } else {
            None
        }
    }
    pub fn as_torque(&self) -> Option<Torque> {
        if let Self::TorqueVal(v) = self {
            Some(*v)
        } else {
            None
        }
    }
    pub fn as_rotational_stiffness(&self) -> Option<RotationalStiffness> {
        if let Self::RotationalStiffnessVal(v) = self {
            Some(*v)
        } else {
            None
        }
    }
    pub fn as_rotational_damping(&self) -> Option<RotationalDamping> {
        if let Self::RotationalDampingVal(v) = self {
            Some(*v)
        } else {
            None
        }
    }
    pub fn as_linear_stiffness(&self) -> Option<LinearStiffness> {
        if let Self::LinearStiffnessVal(v) = self {
            Some(*v)
        } else {
            None
        }
    }
    pub fn as_moment_of_inertia(&self) -> Option<MomentOfInertia> {
        if let Self::MomentOfInertiaVal(v) = self {
            Some(*v)
        } else {
            None
        }
    }
}

#[cfg(test)]
mod mass_tests {
    use super::*;
    #[test]
    fn mass_units_are_typed_convertible_and_readable() {
        for (literal, kilograms) in [
            ("2kg", 2.),
            ("500g", 0.5),
            ("250mg", 0.00025),
            ("1ug", 1e-9),
            ("1µg", 1e-9),
            ("1μg", 1e-9),
            ("1ng", 1e-12),
            ("1t", 1000.),
            ("2tonnes", 2000.),
            ("1Mg", 1000.),
            ("1Yg", 1e21),
        ] {
            let config = compile_code(&format!("mass = {literal}\n")).unwrap();
            let Rhs::Val(Val::UnitedVal(mass)) = config.vars.resolve("mass").unwrap().unwrap()
            else {
                panic!()
            };
            assert_eq!(mass.unit(), Unit::Mass);
            assert_eq!(
                mass.as_mass().unwrap().get::<kilogram>(),
                kilograms,
                "{literal}"
            );
            let source = mass.to_source().unwrap();
            let reparsed = compile_code(&format!("mass = {source}\n")).unwrap();
            let Rhs::Val(Val::UnitedVal(value)) = reparsed.vars.resolve("mass").unwrap().unwrap()
            else {
                panic!()
            };
            assert_eq!(value.si_value(), mass.si_value(), "{literal}: {source}");
            if literal == "250mg" {
                assert_eq!(source, "250mg");
            }
        }
        let config = compile_code("lb = 1lb\noz = 1oz\n").unwrap();
        let Rhs::Val(Val::UnitedVal(mass)) = config.vars.resolve("lb").unwrap().unwrap() else {
            panic!()
        };
        assert_eq!(mass.as_mass().unwrap().get::<pound>(), 1.);
        assert!(compile_code("# @type mass\n# @min 500g\n# @max 2kg\nload = 1kg\n").is_ok());
        assert!(
            compile_code_with_state(
                "# @type mass\n# @min 500g\nload = 1m\n",
                std::path::Path::new("."),
                None,
                std::io::sink(),
                false
            )
            .is_err()
        );
    }
}

#[cfg(test)]
mod mechanics_tests {
    use super::*;

    fn value(source: &str) -> anyhow::Result<UnitVal> {
        let config = compile_code(&format!("value = {source}\n"))?;
        match config.vars.resolve("value")? {
            Some(Rhs::Val(Val::UnitedVal(value))) => Ok(value),
            other => Err(anyhow!("{source}: not a single quantity: {other:?}")),
        }
    }
    fn rejects(source: &str) -> bool {
        compile_code_with_state(
            source,
            std::path::Path::new("."),
            None,
            std::io::sink(),
            false,
        )
        .is_err()
    }

    #[test]
    fn mechanical_units_parse_to_distinct_dimensions_in_si() {
        use std::f64::consts::PI;
        for (literal, unit, si) in [
            ("2rad/s", Unit::AngularVelocity, 2.),
            ("180deg/s", Unit::AngularVelocity, PI),
            ("60rpm", Unit::AngularVelocity, 2. * PI),
            ("0.5rev/s", Unit::AngularVelocity, PI),
            ("250mN", Unit::Force, 0.25),
            ("9.81N", Unit::Force, 9.81),
            ("1.5kN", Unit::Force, 1500.),
            ("-2e3N", Unit::Force, -2000.),
            ("2Nm", Unit::Torque, 2.),
            ("2N*m", Unit::Torque, 2.),
            ("300mNm", Unit::Torque, 0.3),
            ("300mN*m", Unit::Torque, 0.3),
            ("4kNm", Unit::Torque, 4000.),
            ("4kN*m", Unit::Torque, 4000.),
            ("12Nm/rad", Unit::RotationalStiffness, 12.),
            ("12N*m/rad", Unit::RotationalStiffness, 12.),
            ("5mNm/rad", Unit::RotationalStiffness, 0.005),
            ("3kNm/rad", Unit::RotationalStiffness, 3000.),
            ("0.2Nms/rad", Unit::RotationalDamping, 0.2),
            ("0.2N*m*s/rad", Unit::RotationalDamping, 0.2),
            ("7mNms/rad", Unit::RotationalDamping, 0.007),
            ("2kNms/rad", Unit::RotationalDamping, 2000.),
            ("800N/m", Unit::LinearStiffness, 800.),
            ("2kN/m", Unit::LinearStiffness, 2000.),
            ("2N/mm", Unit::LinearStiffness, 2000.),
            ("0.01kgm2", Unit::MomentOfInertia, 0.01),
            ("0.01kgm^2", Unit::MomentOfInertia, 0.01),
            ("0.01kg*m2", Unit::MomentOfInertia, 0.01),
            ("0.01kg*m^2", Unit::MomentOfInertia, 0.01),
        ] {
            let parsed = value(literal).unwrap();
            assert_eq!(parsed.unit(), unit, "{literal}");
            assert!(
                (parsed.si_value() - si).abs() <= 1e-12 * si.abs().max(1.),
                "{literal}: {} != {si}",
                parsed.si_value()
            );
        }
        let torque = value("2Nm").unwrap().as_torque().unwrap();
        assert_eq!(torque.get::<newton_meter>(), 2.);
        let stiffness = value("2Nm/rad").unwrap().as_rotational_stiffness().unwrap();
        let from_stiffness: Torque = (stiffness * Angle::new::<radian>(0.5)).into();
        assert_eq!(from_stiffness.get::<newton_meter>(), 1.);
        let damping = value("2Nms/rad").unwrap().as_rotational_damping().unwrap();
        let from_damping: Torque = (damping * AngularVelocity::new::<radian_per_second>(3.)).into();
        assert_eq!(from_damping.get::<newton_meter>(), 6.);
        let spring = value("100N/m").unwrap().as_linear_stiffness().unwrap();
        let force: Force = spring * Length::new::<meter>(0.02);
        assert_eq!(force.get::<newton>(), 2.);
        let inertia = value("3kgm2").unwrap().as_moment_of_inertia().unwrap();
        assert_eq!(inertia.get::<kilogram_square_meter>(), 3.);
        assert_eq!(
            value("60rpm")
                .unwrap()
                .as_angular_velocity()
                .unwrap()
                .get::<revolution_per_second>(),
            1.
        );
        assert!(value("2Nm").unwrap().as_rotational_stiffness().is_none());
    }

    #[test]
    fn lexer_takes_the_longest_unit_and_keeps_case() {
        // Longer spellings win over their prefixes: `N` vs `Nm`, `m` vs `mN`,
        // `rad` vs `rad/s`, `kg` vs `kgm2`, `N/m` vs `N/mm`.
        for (literal, unit) in [
            ("1N", Unit::Force),
            ("1mN", Unit::Force),
            ("1Nm", Unit::Torque),
            ("1mNm", Unit::Torque),
            ("1Nm/rad", Unit::RotationalStiffness),
            ("1Nms/rad", Unit::RotationalDamping),
            ("1N/m", Unit::LinearStiffness),
            ("1N/mm", Unit::LinearStiffness),
            ("1rad", Unit::Angle),
            ("1rad/s", Unit::AngularVelocity),
            ("1deg", Unit::Angle),
            ("1deg/s", Unit::AngularVelocity),
            ("1rpm", Unit::AngularVelocity),
            ("1kg", Unit::Mass),
            ("1kgm2", Unit::MomentOfInertia),
            ("1m", Unit::Length),
            ("1mm", Unit::Length),
            ("1nm", Unit::Length),
            ("1m/s", Unit::Velocity),
            ("1m/s2", Unit::Acceleration),
            ("1ms", Unit::Time),
            ("1min", Unit::Time),
        ] {
            assert_eq!(value(literal).unwrap().unit(), unit, "{literal}");
        }
        // `Nm` is newton-metres, `nm` nanometres.
        assert_eq!(value("1nm").unwrap().si_value(), 1e-9);
        assert_eq!(value("1Nm").unwrap().si_value(), 1.);
        // Ranges and arrays keep each bound whole.
        let config = compile_code("r = 1Nm..2kNm\na = [1N, 2kN, 3mN]\ns = 1N/m..\n").unwrap();
        let Some(Rhs::Range {
            from: Some(Val::UnitedVal(from)),
            to: Some(Val::UnitedVal(to)),
        }) = config.vars.resolve("r").unwrap()
        else {
            panic!()
        };
        assert_eq!((from.unit(), to.unit()), (Unit::Torque, Unit::Torque));
        assert_eq!(to.si_value(), 2000.);
        let Some(Rhs::Array(values)) = config.vars.resolve("a").unwrap() else {
            panic!()
        };
        assert_eq!(values.len(), 3);
        // Incomplete or unknown compounds are errors, not a shorter unit plus junk.
        for invalid in [
            "1Nms",
            "1N*ms/rad",
            "1Nm/s",
            "1N/rad",
            "1kgm",
            "1kg*m",
            "1rad/s2",
            "1N/m2",
            "1N*m/s",
            "1kNm*s/rad",
            "1MN",
            "1rev",
        ] {
            assert!(
                rejects(&format!("value = {invalid}\n")),
                "{invalid} should not compile"
            );
        }
        // A wrong spacing breaks the literal instead of guessing.
        assert!(rejects("value = 1 Nm\n"));
    }

    #[test]
    fn mechanical_constraints_keep_equal_dimensions_apart() {
        for (ty, good, wrong) in [
            ("angular_velocity", "30rpm", "30Hz"),
            ("force", "10N", "10Nm"),
            ("torque", "2Nm", "2Nm/rad"),
            ("rotational_stiffness", "2Nm/rad", "2Nm"),
            ("rotational_damping", "2Nms/rad", "2Nm/rad"),
            ("linear_stiffness", "2N/m", "2N"),
            ("moment_of_inertia", "2kgm2", "2kg"),
        ] {
            assert!(
                compile_code(&format!("# @type {ty}\nvalue = {good}\n")).is_ok(),
                "{ty} {good}"
            );
            assert!(
                rejects(&format!("# @type {ty}\nvalue = {wrong}\n")),
                "{ty} {wrong}"
            );
            assert!(
                compile_code(&format!("# @type array<{ty}>\nvalue = [{good}, {good}]\n")).is_ok()
            );
            assert!(compile_code(&format!("# @type range<{ty}>\nvalue = {good}..\n")).is_ok());
        }
        // Bounds compare across spellings of one dimension only.
        let rules = "# @type torque\n# @min 100mNm\n# @max 2kNm\n";
        assert!(compile_code(&format!("{rules}value = 1.5kN*m\n")).is_ok());
        assert!(rejects(&format!("{rules}value = 3kNm\n")));
        assert!(rejects(&format!("{rules}value = 50mNm\n")));
        assert!(rejects("# @min 1Nm\nvalue = 2Nm/rad\n"));
        assert!(rejects("# @max 1N/m\nvalue = 2N\n"));
        assert!(compile_code("# @min 30rpm\n# @max 360deg/s\nvalue = 4rad/s\n").is_ok());
        assert!(rejects("# @min 30rpm\nvalue = 3rad/s\n"));
        // A typed range refuses a bound of an equal SI dimension but another kind.
        assert!(rejects("# @type range<torque>\nvalue = 1Nm..2Nm/rad\n"));
        assert!(rejects(
            "# @type range<linear_stiffness>\nvalue = 1N/m..2N\n"
        ));
    }

    #[test]
    fn mechanical_units_format_readably_and_roundtrip() {
        for (literal, formatted) in [
            ("2rad/s", "2rad/s"),
            ("0.25mN", "0.25mN"),
            ("250mN", "250mN"),
            ("1500N", "1.5kN"),
            ("2N*m", "2Nm"),
            ("0.3Nm", "300mNm"),
            ("4000Nm", "4kNm"),
            ("12N*m/rad", "12Nm/rad"),
            ("0.005Nm/rad", "5mNm/rad"),
            ("0.2N*m*s/rad", "200mNms/rad"),
            ("2kNms/rad", "2kNms/rad"),
            ("800N/m", "800N/m"),
            ("2N/mm", "2kN/m"),
            ("0.01kg*m^2", "0.01kgm2"),
            ("0Nm/rad", "0Nm/rad"),
        ] {
            let parsed = value(literal).unwrap();
            assert_eq!(parsed.to_source().unwrap(), formatted, "{literal}");
            assert_eq!(value(formatted).unwrap(), parsed, "{formatted}");
        }
        let rpm = value("60rpm").unwrap();
        assert_eq!(value(&rpm.to_source().unwrap()).unwrap(), rpm);
    }
}
