#[derive(Clone, Copy)]
struct Ray {
    pos: [f64; 2],
    dir: [f64; 2],
}

fn dot(a: [f64; 2], b: [f64; 2]) -> f64 {
    a[0] * b[0] + a[1] * b[1]
}

fn length(a: [f64; 2]) -> f64 {
    dot(a, a).sqrt()
}

fn index(rho: f64, mass: f64) -> f64 {
    let a = mass / (2.0 * rho);
    (1.0 + a).powi(3) / (1.0 - a)
}

fn derivative(ray: Ray, mass: f64) -> Ray {
    let rho = length(ray.pos);
    let a = mass / (2.0 * rho);
    let coefficient = -(a / rho) * (3.0 / (1.0 + a) + 1.0 / (1.0 - a));
    let gradient = [
        coefficient * ray.pos[0] / rho,
        coefficient * ray.pos[1] / rho,
    ];
    let projected = dot(ray.dir, gradient);
    Ray {
        pos: ray.dir,
        dir: [
            gradient[0] - projected * ray.dir[0],
            gradient[1] - projected * ray.dir[1],
        ],
    }
}

fn add(ray: Ray, terms: &[(f64, Ray)], h: f64) -> Ray {
    let mut result = ray;
    for (weight, k) in terms {
        for axis in 0..2 {
            result.pos[axis] += h * *weight * k.pos[axis];
            result.dir[axis] += h * *weight * k.dir[axis];
        }
    }
    result
}

fn rk4(ray: Ray, mass: f64, h: f64) -> Ray {
    let k1 = derivative(ray, mass);
    let k2 = derivative(add(ray, &[(0.5, k1)], h), mass);
    let k3 = derivative(add(ray, &[(0.5, k2)], h), mass);
    let k4 = derivative(add(ray, &[(1.0, k3)], h), mass);
    let mut next = add(
        ray,
        &[
            (1.0 / 6.0, k1),
            (1.0 / 3.0, k2),
            (1.0 / 3.0, k3),
            (1.0 / 6.0, k4),
        ],
        h,
    );
    let norm = length(next.dir);
    next.dir[0] /= norm;
    next.dir[1] /= norm;
    next
}

#[derive(Debug, PartialEq, Eq)]
enum Outcome {
    Captured,
    Escaped,
}

struct TraceResult {
    outcome: Outcome,
    max_relative_impact_drift: f64,
}

fn trace(impact_ratio: f64, mass: f64, step_factor: f64) -> TraceResult {
    let start_radius = 100.0 * mass;
    let critical = 3.0 * 3.0_f64.sqrt() * mass;
    let wanted_impact = impact_ratio * critical;
    let sine = wanted_impact / (index(start_radius, mass) * start_radius);
    assert!(sine.abs() < 1.0);

    let mut ray = Ray {
        pos: [start_radius, 0.0],
        dir: [-(1.0 - sine * sine).sqrt(), sine],
    };
    let initial_impact = wanted_impact;
    let mut max_drift: f64 = 0.0;

    for _ in 0..25000 {
        let rho = length(ray.pos);
        let radial_velocity = dot(ray.pos, ray.dir);
        let angular_momentum = ray.pos[0] * ray.dir[1] - ray.pos[1] * ray.dir[0];
        let actual_impact = index(rho, mass) * angular_momentum.abs();
        max_drift = max_drift.max((actual_impact / initial_impact - 1.0).abs());

        if rho <= 0.5 * mass * 1.004 {
            return TraceResult {
                outcome: Outcome::Captured,
                max_relative_impact_drift: max_drift,
            };
        }
        if rho > start_radius && radial_velocity > 0.0 {
            return TraceResult {
                outcome: Outcome::Escaped,
                max_relative_impact_drift: max_drift,
            };
        }
        let h = (step_factor * rho)
            .min(0.8 * mass)
            .min(0.3 * (rho - 0.5 * mass))
            .max(0.00001 * mass);
        ray = rk4(ray, mass, h);
    }
    panic!("Photon did not terminate within the numerical budget");
}

#[test]
fn rays_below_critical_impact_are_captured() {
    for ratio in [0.5, 0.9, 0.98] {
        assert_eq!(trace(ratio, 0.5, 0.01).outcome, Outcome::Captured);
    }
}

#[test]
fn rays_above_critical_impact_escape() {
    for ratio in [1.02, 1.1, 1.5] {
        assert_eq!(trace(ratio, 0.5, 0.01).outcome, Outcome::Escaped);
    }
}

#[test]
fn impact_parameter_is_conserved_numerically() {
    for ratio in [0.9, 1.1, 2.0] {
        let result = trace(ratio, 0.5, 0.005);
        assert!(
            result.max_relative_impact_drift < 1.0e-4,
            "b drift too high for ratio {ratio}: {}",
            result.max_relative_impact_drift
        );
    }
}

#[test]
fn capture_escape_classification_converges_with_step_size() {
    for ratio in [0.97, 1.03] {
        assert_eq!(
            trace(ratio, 0.5, 0.015).outcome,
            trace(ratio, 0.5, 0.005).outcome
        );
    }
}

#[test]
fn weak_field_deflection_approaches_four_m_over_b() {
    let mass = 0.5;
    let impact = 50.0 * mass;
    let radius = 1000.0 * mass;
    let sine = impact / (index(radius, mass) * radius);
    let initial = [-(1.0 - sine * sine).sqrt(), sine];
    let mut ray = Ray {
        pos: [radius, 0.0],
        dir: initial,
    };

    let mut deflection = None;
    for _ in 0..25000 {
        let rho = length(ray.pos);
        if rho >= radius && dot(ray.pos, ray.dir) > 0.0 {
            deflection = Some(dot(initial, ray.dir).clamp(-1.0, 1.0).acos());
            break;
        }
        let h = (0.01 * rho).min(0.8 * mass);
        ray = rk4(ray, mass, h);
    }

    let measured = deflection.expect("Weak-field ray did not escape");
    let predicted = 4.0 * mass / impact;
    let relative_error = (measured - predicted).abs() / predicted;
    assert!(
        relative_error < 0.12,
        "Deflection {measured} differs from weak-field {predicted} by {relative_error}"
    );
}
