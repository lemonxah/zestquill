use super::*;

fn sight(wide: f32, lanes: usize) -> Sight {
    Sight {
        zoom: 1.0,
        at: Vector::ZERO,
        size: Size::new(900.0, 600.0),
        text: 14.0,
        wide,
        lanes,
    }
}

#[test]
fn the_place_under_the_pointer_stays_there_while_zooming() {
    let mut own = sight(9000.0, 14);
    own.at = Vector::new(3000.0, 200.0);
    let anchor = Point::new(600.0, 300.0);
    let place = own.place(anchor.x);
    for by in [1.2, 0.8, 0.5] {
        let new = own.zoomed(by, Some(anchor));
        assert!((new.place(anchor.x) - place).abs() < 3.0, "{new:?}");
    }
    assert_eq!(own.zoomed(1000.0, None).zoom, MOST);
    assert_eq!(own.zoomed(0.00001, None).zoom, LEAST);
}

#[test]
fn everything_fits_and_scrolling_ends_at_the_edges() {
    for (wide, lanes) in [(400.0, 3), (9000.0, 14), (30000.0, 20)] {
        let own = sight(wide, lanes).fitted();
        assert!(own.whole().width <= own.body().width + 1.0, "{own:?}");
    }
    let mut own = sight(9000.0, 14);
    own.at = Vector::new(1e9, 1e9);
    let own = own.clamped();
    let (whole, body) = (own.whole(), own.body());
    assert_eq!(own.at.x, (whole.width - body.width).round());
    assert_eq!(own.at.y, (whole.height - body.height).round());
    let small = sight(100.0, 2);
    assert_eq!(small.clamped().at, Vector::ZERO);
    assert_eq!(small.lane_at(small.y(1)), Some(1));
    assert!(small.lane_at(10.0).is_none() && small.lane_at(590.0).is_none());
}

#[test]
fn the_bars_show_the_part_in_sight_and_lead_to_both_ends() {
    let own = sight(9000.0, 14);
    let [across, down] = own.bars();
    let (across, down) = (across.unwrap(), down.unwrap());
    let (whole, body) = (own.whole(), own.body());
    assert_eq!((across.x, down.y), (body.x, body.y));
    let by = Vector::new(body.width - across.width, body.height - down.height);
    assert!((own.slid(true, by).x - (whole.width - body.width)).abs() < 1.0);
    assert!((own.slid(false, by).y - (whole.height - body.height)).abs() < 1.0);
    let mut end = own;
    end.at = Vector::new(1e9, 1e9);
    let [across, down] = end.clamped().bars();
    let (across, down) = (across.unwrap(), down.unwrap());
    assert!((across.x + across.width - body.x - body.width).abs() < 1.0);
    assert!((down.y + down.height - body.y - body.height).abs() < 1.0);
    assert_eq!(sight(100.0, 2).bars(), [None, None]);
    assert_eq!(sight(100.0, 2).slid(true, by), Vector::ZERO);
}
