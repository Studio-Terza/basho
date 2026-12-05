use map_class::Zoom;
use tile_shapes::{TileShape, WorldPoint};

use crate::TileLayer;
use crate::drawn_as::DrawnAs;

#[derive(Clone, Debug, PartialEq)]
pub struct TileItem {
    drawn: DrawnAs,
    shape: TileShape,
}

impl TileItem {
    #[must_use]
    pub fn new(drawn: DrawnAs, shape: TileShape) -> TileItem {
        TileItem { drawn, shape }
    }

    #[must_use]
    pub fn sea(shape: TileShape) -> TileItem {
        TileItem {
            drawn: DrawnAs::new(TileLayer::Sea, Zoom::LEAST, Vec::new()),
            shape,
        }
    }

    #[must_use]
    pub fn coast(&self) -> Option<&[WorldPoint]> {
        self.shape
            .line()
            .filter(|_| self.drawn.layer() == TileLayer::Coast)
    }

    #[must_use]
    pub fn drawn(&self) -> &DrawnAs {
        &self.drawn
    }

    #[must_use]
    pub fn shape(&self) -> &TileShape {
        &self.shape
    }
}
