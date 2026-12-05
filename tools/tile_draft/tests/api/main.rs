use guide::Trip;
use map_class::Zoom;
use std::sync::LazyLock;
use tile_draft::{DrawnAs, Pyramid, TileItem, TileLayer};
use tile_shapes::{Corridor, LonLat, TileShape, WorldPoint};

static SAMPLE: LazyLock<Trip> = LazyLock::new(|| {
    include_str!("../../../../data/trips/sample.toml")
        .parse()
        .expect("the sample trip loads")
});

#[test]
fn a_road_in_the_corridor_reaches_every_zoom_from_its_first() {
    let first = SAMPLE.itinerary().days()[0]
        .legs()
        .iter()
        .find_map(|leg| leg.line().points().first().copied())
        .expect("the sample trip has a line");
    let lon = first.lon().angle().degrees();
    let lat = first.lat().angle().degrees();
    let line = [LonLat::new(lon, lat), LonLat::new(lon + 0.001, lat + 0.001)];
    let road = TileItem::new(
        DrawnAs::new(tile_draft::TileLayer::Road, Zoom::LEAST, Vec::new()),
        TileShape::Line(line.into_iter().map(WorldPoint::of_lon_lat).collect()),
    );
    let mut pyramid = Pyramid::new(Corridor::of_trip(&SAMPLE));
    pyramid.take(&road);
    assert_eq!(pyramid.zooms().first(), Some(&Zoom::LEAST));
    assert_eq!(pyramid.zooms().last(), Some(&Zoom::MOST));
    assert!(pyramid.archive().expect("packs").tiles_len() >= 8);
}

#[test]
fn only_a_coastline_line_is_read_back_as_coast_and_sea_is_its_own_layer() {
    let line: Vec<WorldPoint> = [LonLat::new(141.0, 38.3), LonLat::new(141.1, 38.4)]
        .into_iter()
        .map(WorldPoint::of_lon_lat)
        .collect();
    let drawn = |layer| DrawnAs::new(layer, Zoom::LEAST, Vec::new());
    let coast = TileItem::new(drawn(TileLayer::Coast), TileShape::Line(line.clone()));
    let road = TileItem::new(drawn(TileLayer::Road), TileShape::Line(line.clone()));
    let spot = TileItem::new(drawn(TileLayer::Coast), TileShape::Spot(line[0]));
    assert_eq!(coast.coast(), Some(line.as_slice()));
    assert_eq!(road.coast(), None);
    assert_eq!(spot.coast(), None);
    let sea = TileItem::sea(TileShape::Area(vec![vec![line.clone()]]));
    assert_eq!(sea.drawn(), &drawn(TileLayer::Sea));
    assert_eq!(sea.shape(), &TileShape::Area(vec![vec![line]]));
}
