use std::cmp::Ordering;

use crate::WorldPoint;
use tiles::GridAxis;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum RunEnd {
    Goes,
    Stops,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Margin {
    #[default]
    Buffered,
    Exact,
}

impl Margin {
    const BUFFER: f64 = 64.0;

    fn reach(self) -> f64 {
        match self {
            Margin::Buffered => Self::BUFFER,
            Margin::Exact => 0.0,
        }
    }

    fn span(self, start: WorldPoint, finish: WorldPoint) -> Option<[f64; 2]> {
        let along = finish - start;
        let least = -self.reach();
        let most = WorldPoint::EXTENT + self.reach();
        [GridAxis::Across, GridAxis::Down]
            .into_iter()
            .flat_map(|axis| {
                [
                    [-along.along(axis), start.along(axis) - least],
                    [along.along(axis), most - start.along(axis)],
                ]
            })
            .try_fold([0.0, 1.0], |[from, to], [rate, room]| {
                match rate.partial_cmp(&0.0) {
                    Some(Ordering::Less) => Some([f64::max(from, room / rate), to]),
                    Some(Ordering::Greater) => Some([from, f64::min(to, room / rate)]),
                    _ => (room >= 0.0).then_some([from, to]),
                }
            })
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct LineRuns {
    finished: Vec<Vec<WorldPoint>>,
    open: Vec<WorldPoint>,
    margin: Margin,
}

impl LineRuns {
    #[must_use]
    pub fn inside(line: &[WorldPoint]) -> Vec<Vec<WorldPoint>> {
        Self::within(line, Margin::Buffered)
    }

    #[must_use]
    pub fn within(line: &[WorldPoint], margin: Margin) -> Vec<Vec<WorldPoint>> {
        let start = LineRuns {
            margin,
            ..LineRuns::default()
        };
        let runs = line
            .iter()
            .zip(line.iter().skip(1))
            .fold(start, |runs, (start, finish)| {
                runs.with_step(*start, *finish)
            })
            .stopped();
        runs.finished
    }

    fn with_step(self, start: WorldPoint, finish: WorldPoint) -> LineRuns {
        match self.margin.span(start, finish) {
            Some([from, to]) if from <= to => {
                let end = if to < 1.0 {
                    RunEnd::Stops
                } else {
                    RunEnd::Goes
                };
                let joined = self.joined(start.toward(finish, from), start.toward(finish, to));
                if end == RunEnd::Stops {
                    joined.stopped()
                } else {
                    joined
                }
            }
            _ => self.stopped(),
        }
    }

    fn joined(mut self, from: WorldPoint, to: WorldPoint) -> LineRuns {
        self.open.extend(self.open.is_empty().then_some(from));
        self.open.push(to);
        self
    }

    fn stopped(mut self) -> LineRuns {
        let run = std::mem::take(&mut self.open);
        self.finished.extend((!run.is_empty()).then_some(run));
        self
    }
}
