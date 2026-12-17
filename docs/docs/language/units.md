# Units and dimensions

All quantities use typed `uom` values (`uom::si::f64` where uom names the
quantity). All dimensions are listed below:

| Dimension | Literal spellings | Rust type / serde adapter |
| --- | --- | --- |
| Length | SI-prefixed metres (`ym`–`Ym`, including `um`/`µm`/`μm`), `ft`, `in`, `mi`, `yd`, and astronomical units | `Length` / `length` |
| Time | SI-prefixed seconds (`ys`–`Ys`, including `us`/`µs`), `min`, `h`, `d`, and `a` | `Time` / `time` |
| Mass | SI-prefixed grams (`yg`–`Yg`, including `ug`/`µg`, `mg`, `g`, `kg`), `t`/`tonne`/`tonnes`, `lb`/`pound`/`pounds`, `oz`/`ounce`/`ounces` | `Mass` / `mass` |
| Angle | `deg`, `rad`, `mrad`, `urad`, `µrad` | `Angle` / `angle` |
| Frequency | `mHz`, `Hz`, `kHz`, `MHz`, `GHz` | `Frequency` / `frequency` |
| Velocity | `mm/s`, `cm/s`, `m/s`, `km/h` | `Velocity` / `velocity` |
| Acceleration | `mm/s2`, `cm/s2`, `m/s2` (also `/s^2`) | `Acceleration` / `acceleration` |
| Angular velocity | `rad/s`, `deg/s`, `rpm`, `rev/s` | `AngularVelocity` / `angular_velocity` |
| Force | `mN`, `N`, `kN` | `Force` / `force` |
| Torque | `mNm`, `Nm`, `kNm` (also `N*m`) | `Torque` / `torque` |
| Rotational stiffness | `mNm/rad`, `Nm/rad`, `kNm/rad` (also `N*m/rad`) | `RotationalStiffness` / `rotational_stiffness` |
| Rotational damping | `mNms/rad`, `Nms/rad`, `kNms/rad` (also `N*m*s/rad`) | `RotationalDamping` / `rotational_damping` |
| Linear stiffness | `N/m`, `kN/m`, `N/mm` | `LinearStiffness` / `linear_stiffness` |
| Moment of inertia | `kgm2` (also `kgm^2`, `kg*m2`, `kg*m^2`) | `MomentOfInertia` / `moment_of_inertia` |

```ratslang
# Lunar rover, landing site Shackleton rim.

# @type angle
# @min 0deg
# @max 180deg
camera.field_of_view = 90deg
mast.pan_resolution = 500urad

# @type frequency
# @min 1Hz
imu.rate = 2kHz

# 0.54km/h and 0.15m/s are the same speed.
# @type velocity
# @max 0.2m/s
drive.top_speed = 0.54km/h

# The Moon pulls a sixth as hard.
# @type acceleration
gravity = 1.62m/s2

# @type mass
# @min 500g
# @max 5kg
arm.payload = 2kg
sample_mass = 250mg
regolith_scoops = [20g, 35g, 50g]
allowed_payload = 500g..5kg
lander = 1.5t
souvenir = 2lb
```

## Mechanical quantities

```ratslang
# Rover arm, shoulder joint.

# @type angular_velocity
# @max 30rpm
shoulder.max_speed = 90deg/s

# @type torque
# @max 2kNm
shoulder.torque_limit = 350N*m

# @type rotational_stiffness
shoulder.stiffness = 12kNm/rad

# @type rotational_damping
shoulder.damping = 40Nms/rad

# @type moment_of_inertia
forearm.inertia = 0.35kgm2

# @type linear_stiffness
gripper.spring = 2N/mm

# @type force
gripper.max_force = 150N
```

Torque and rotational stiffness share an SI dimension, because uom counts the
radian as dimensionless, yet they stay distinct: `@type torque` refuses `2Nm/rad`,
a bound in `Nm` does not compare with a value in `Nm/rad`, and
`Quantity<Torque>` refuses a stiffness. The same holds for linear stiffness and
every other kg·s⁻² quantity. A prefix belongs to the newton (`kNm` is kN·m,
`mNm` is mN·m), and `Nm` is newton-metres, never nanometres (`nm`). Write a
literal without spaces: `350N*m`, not `350 N*m`.

uom names angular velocity, force, torque and moment of inertia. It has no
rotational stiffness, rotational damping or linear stiffness, and its
dimensionally equal quantities (energy, angular momentum, surface tension)
would let one pass for another. Ratslang therefore defines
`RotationalStiffness`, `RotationalDamping` and `LinearStiffness` as uom
quantities with their own kind. They multiply and divide with other uom
quantities, but have no uom units for `new`/`get`. Read the SI value with
`.value` and build one with `SiQuantity::from_si_value`:

```rust
use ratslang::{Angle, RotationalStiffness, SiQuantity, Torque, newton_meter, radian};
let stiffness = RotationalStiffness::from_si_value(12.0); // N·m/rad
let torque: Torque = (stiffness * Angle::new::<radian>(0.5)).into();
assert_eq!(torque.get::<newton_meter>(), 6.0);
assert_eq!(stiffness.value, 12.0);
```

These values work in arrays, matrices, ranges, constraints, and schema
completion/hover. Bounds compare across units while rejecting mismatched
dimensions. With serde enabled, use `Quantity<T>` for any type in the table
(`Quantity<Mass>`, `Quantity<Torque>`, `Quantity<RotationalStiffness>`, ...), or
attach the corresponding `ratslang::serde` field adapter to a direct uom field.
Serialization chooses readable units. It may normalize degrees to radians, km/h
to m/s, rpm to rad/s, `N*m` to `Nm` or `N/mm` to `kN/m`.

---

For direct uom fields, the same adapters work in both directions:

```rust
use ratslang::{Mass, kilogram};
use ratslang::serde::Quantity;
use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize)]
struct Payload {
    #[serde(with = "ratslang::serde::mass")]
    maximum: Mass,
    samples: Vec<Quantity<Mass>>,
}
let payload: Payload = ratslang::from_str(
    "maximum = 2kg\nsamples = [250mg, 1g, 5ug]\n",
)?;
assert_eq!(payload.maximum.get::<kilogram>(), 2.0);
let source = ratslang::to_string(&payload)?;
```

## Time and length spellings

Time accepts SI-prefixed seconds, `min`/`minute`/`minutes`, `h`/`hour`/`hours`,
`d`/`day`/`days`, `a`/`year`/`years`, `shake`/`shakes`, sidereal variants such as
`second_sidereal`, and `year_tropical`. Use `2min`, rather than `2mins`.

Length also accepts `feet`, `inches`, `yards`, `miles`, `chains`, `rods`, `fathom`,
`angstrom`/`Å`, `micron`/`µ`, `mil`, `microinch`, `bohr_radius`, `fermi`,
`au`/`ua`/`astronomical_unit`, `light_year`/`l.y.`, `pc`, and `nautical_mile`.
Plural word forms are accepted where declared by the lexer. Spellings are
case-sensitive: `mHz` and `MHz` differ by a factor of a billion.

Serialization selects readable units while preserving the underlying SI value.
For example, small lengths may become `um` and a mass may become `250mg`.
Use types re-exported by Ratslang (or `ratslang::uom`) to keep the same `uom`
version as the library.
