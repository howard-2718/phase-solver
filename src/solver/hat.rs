use crate::solver::Point;

use crate::globals::{TRANSDUCER_SPACING, EMITTER_RADIUS};

pub struct Hat {
    pub transducers: Vec<Point>,
    pub phase_res: f32,
    pub z: f32,
    pub twin_cps: bool,
}

impl Hat {
    pub fn new(phase_res: f32, z: f32, twin_cps: bool) -> Hat {
        let mut transducers: Vec<Point> = vec![];
        let n_transducers: usize = 16;
        let sep: f32 = TRANSDUCER_SPACING;

        for i in 0..n_transducers {
            for j in 0..n_transducers {
                transducers.push(Point {
                    x: EMITTER_RADIUS + i as f32 * sep,
                    y: EMITTER_RADIUS + j as f32 * sep,
                    z: z,
                })
            }
        }

        return Hat {
            transducers,
            phase_res,
            z,
            twin_cps,
        };
    }
}