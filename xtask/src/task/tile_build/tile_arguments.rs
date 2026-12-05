use std::ffi::OsStr;
use std::path::{Path, PathBuf};

use guide::words::Spelling;

use crate::task::failure::Failure;
use crate::task::flag::Flag;
use newtype::Newtype;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TileArguments {
    trip: Option<PathBuf>,
    regions: Vec<PathBuf>,
}

impl TileArguments {
    const TRIP_EXTENSION: &str = "toml";

    pub fn from_flags(flags: impl Iterator<Item = Flag>) -> Result<TileArguments, Failure> {
        let paths: Vec<PathBuf> = flags.map(|flag| PathBuf::from(flag.into_inner())).collect();
        let trip = paths.iter().find(|path| Self::names_trip(path)).cloned();
        let regions: Vec<PathBuf> = paths
            .into_iter()
            .filter(|path| !Self::names_trip(path))
            .collect();
        if regions.is_empty() {
            Err(Failure::Usage(Spelling::new(
                "usage: cargo xtask tile-build [trip.toml] <file.osm.pbf> ...".to_owned(),
            )))
        } else {
            Ok(TileArguments { trip, regions })
        }
    }

    fn names_trip(path: &Path) -> bool {
        path.extension() == Some(OsStr::new(Self::TRIP_EXTENSION))
    }

    #[must_use]
    pub fn trip(&self) -> Option<&Path> {
        self.trip.as_deref()
    }

    #[must_use]
    pub fn regions(&self) -> &[PathBuf] {
        &self.regions
    }
}
