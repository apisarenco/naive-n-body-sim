use pyo3::prelude::*;
use std::collections::BTreeSet;

fn compute_radius(mass: f64) -> f64 {
    mass.powf(0.333) * 0.4
}

#[pyclass]
pub struct Simulation {
    #[pyo3(get)]
    pub total_objects: usize,
    #[pyo3(get)]
    pub masses: Vec<f64>,
    #[pyo3(get)]
    pub radii: Vec<f64>,
    #[pyo3(get)]
    pub px: Vec<f64>,
    #[pyo3(get)]
    pub py: Vec<f64>,
    #[pyo3(get)]
    pub vx: Vec<f64>,
    #[pyo3(get)]
    pub vy: Vec<f64>,
    #[pyo3(get)]
    pub deleted: Vec<bool>,
}

#[pymethods]
impl Simulation {
    #[new]
    pub fn new(
        masses: Vec<f64>,
        px: Vec<f64>,
        py: Vec<f64>,
        vx: Vec<f64>,
        vy: Vec<f64>,
    ) -> Self {
        let n = masses.len();
        let mut radii = Vec::with_capacity(n);
        for &m in &masses {
            radii.push(compute_radius(m));
        }
        let deleted = vec![false; n];
        Simulation {
            total_objects: n,
            masses,
            radii,
            px,
            py,
            vx,
            vy,
            deleted,
        }
    }

    pub fn step(&mut self, dt: f64) {
        // Scale physics by relative time step (normalized such that dt=1/30.0 gives factor=1.0)
        let time_factor = dt * 30.0;
        let mut to_clean = BTreeSet::new();

        for i in 0..self.total_objects {
            if self.deleted[i] {
                continue;
            }
            for j in (i + 1)..self.total_objects {
                if self.deleted[j] {
                    continue;
                }

                // distance on each axis
                let dx = self.px[i] - self.px[j];
                let dy = self.py[i] - self.py[j];

                // square distances
                let dx2 = dx * dx;
                let dy2 = dy * dy;
                let r2 = dx2 + dy2;

                // Used to translate acceleration value into a vector later on
                let normalizer = dx.abs() + dy.abs();

                // check collision
                let collision_limit = (self.radii[i] + self.radii[j]).powi(2);
                if r2 < collision_limit {
                    // j will be removed, i will gain all of j's mass and momentum
                    let total_mass = self.masses[i] + self.masses[j];
                    
                    // new coordinates
                    self.px[i] = (self.px[i] * self.masses[i] + self.px[j] * self.masses[j]) / total_mass;
                    self.py[i] = (self.py[i] * self.masses[i] + self.py[j] * self.masses[j]) / total_mass;
                    
                    // new velocity based on momentum
                    self.vx[i] = (self.vx[i] * self.masses[i] + self.vx[j] * self.masses[j]) / total_mass;
                    self.vy[i] = (self.vy[i] * self.masses[i] + self.vy[j] * self.masses[j]) / total_mass;

                    self.radii[i] = compute_radius(total_mass);
                    self.masses[i] = total_mass;
                    
                    // Cleanup j after all of this is over
                    to_clean.insert(j);
                    self.deleted[j] = true;
                } else {
                    // No collision? Compute interaction
                    let force_i = (normalizer / r2 * self.masses[j] / 1_000_000.0) * time_factor;
                    self.vx[i] -= dx * force_i;
                    self.vy[i] -= dy * force_i;

                    let force_j = (normalizer / r2 * self.masses[i] / 1_000_000.0) * time_factor;
                    self.vx[j] += dx * force_j;
                    self.vy[j] += dy * force_j;
                }
            }

            self.px[i] += self.vx[i] * time_factor;
            self.py[i] += self.vy[i] * time_factor;
        }

        // Clean up deleted objects after the round completion, in reverse order
        for &idx in to_clean.iter().rev() {
            self.masses.remove(idx);
            self.radii.remove(idx);
            self.px.remove(idx);
            self.py.remove(idx);
            self.vx.remove(idx);
            self.vy.remove(idx);
            self.deleted.remove(idx);
            self.total_objects -= 1;
        }
    }
}

#[pymodule]
fn nbody_sim(m: &Bound<'_, PyModule>) -> PyResult<()> {
    m.add_class::<Simulation>()?;
    Ok(())
}
