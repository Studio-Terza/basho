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
        match self.vertex().filter(|at| *at > 0 && *at + 1 < points.len()) {
            None => right_of(self.step),
            Some(at) => {
                if Self::turn(points, at) > 0.0 {
                    right_of(at - 1) && right_of(at)
                } else {
                    right_of(at - 1) || right_of(at)
                }
            }
        }
    }

    fn vertex(self) -> Option<usize> {
        if self.share >= 1.0 {
            Some(self.step + 1)
        } else if self.share <= 0.0 {
            Some(self.step)
        } else {
            None
        }
    }

    fn turn(points: &[WorldPoint], at: usize) -> f64 {
        points
            .get(at - 1)
            .zip(points.get(at))
            .zip(points.get(at + 1))
            .map_or(0.0, |((from, middle), to)| {
                (*middle - *from).cross(*to - *middle)
            })
    }
}
