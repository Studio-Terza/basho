use std::cmp::Ordering;

use crate::WorldPoint;

use super::cell_square::CellSquare;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Nearest {
    gap: f64,
    chain: usize,
    step: usize,
    share: f64,
}

impl Nearest {
    const REACH: f64 = CellSquare::SIDE * CellSquare::SIDE;

    #[must_use]
    pub fn sea_at(point: WorldPoint, chains: &[Vec<WorldPoint>]) -> bool {
        chains
            .iter()
            .enumerate()
            .flat_map(|(chain, points)| {
                points.iter().zip(points.iter().skip(1)).enumerate().map(
                    move |(step, (start, finish))| {
                        Self::on_step(point, [*start, *finish], [chain, step])
                    },
                )
            })
            .min_by(|left, right| left.gap.total_cmp(&right.gap))
            .filter(|found| found.gap <= Self::REACH)
            .is_some_and(|found| found.water_side(chains.get(found.chain), point))
    }

    fn on_step(
        point: WorldPoint,
        [start, finish]: [WorldPoint; 2],
        [chain, step]: [usize; 2],
    ) -> Nearest {
        let share = point.share_along(start, finish);
        Nearest {
            gap: (point - start.toward(finish, share)).squared_length(),
            chain,
            step,
            share,
        }
    }

    fn water_side(self, chain: Option<&Vec<WorldPoint>>, point: WorldPoint) -> bool {
        let points = chain.map_or(&[][..], Vec::as_slice);
        let right_of = |start: usize| -> bool {
            points
                .get(start)
                .zip(points.get(start + 1))
                .is_some_and(|(from, to)| (*to - *from).cross(point - *from) > 0.0)
        };
        let next = self.step + 1;
        if self.share >= 1.0 {
            match Self::turn(points, self.step).partial_cmp(&0.0) {
                Some(Ordering::Greater) => right_of(self.step) && right_of(next),
                _ => right_of(self.step) || right_of(next),
            }
        } else {
            right_of(self.step)
        }
    }

    fn turn(points: &[WorldPoint], step: usize) -> f64 {
        points
            .get(step)
            .zip(points.get(step + 1))
            .zip(points.get(step + 2))
            .map_or(0.0, |((from, middle), to)| {
                (*middle - *from).cross(*to - *middle)
            })
    }
}
