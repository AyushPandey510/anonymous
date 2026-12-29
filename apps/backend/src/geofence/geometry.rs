use super::models::Point;

const EARTH_RADIUS_M: f64 = 6_371_000.0;

pub fn distance_meters(a: Point, b: Point) -> f64 {
    let d_lat = (b.latitude - a.latitude).to_radians();
    let d_lon = (b.longitude - a.longitude).to_radians();
    let lat1 = a.latitude.to_radians();
    let lat2 = b.latitude.to_radians();
    let h = (d_lat / 2.0).sin().powi(2) + lat1.cos() * lat2.cos() * (d_lon / 2.0).sin().powi(2);
    2.0 * EARTH_RADIUS_M * h.sqrt().asin()
}

pub fn contains(center: Point, radius_meters: i32, candidate: Point) -> bool {
    distance_meters(center, candidate) <= radius_meters as f64
}

/// Latitude and longitude ranges that enclose every point within `radius_meters` of a center.
/// Use it to narrow a database query, then check the exact distance.
#[derive(Clone, Copy, Debug)]
pub struct BoundingBox {
    pub min_latitude: f64,
    pub max_latitude: f64,
    pub min_longitude: f64,
    pub max_longitude: f64,
}

pub fn bounding_box(center: Point, radius_meters: f64) -> BoundingBox {
    // A small margin keeps points exactly on the edge inside despite rounding.
    let angle = radius_meters * 1.001 / EARTH_RADIUS_M;
    let min_latitude = center.latitude - angle.to_degrees();
    let max_latitude = center.latitude + angle.to_degrees();

    // Near a pole every longitude can be in range.
    let mut min_longitude = -180.0;
    let mut max_longitude = 180.0;
    if min_latitude > -90.0 && max_latitude < 90.0 {
        let delta = (angle.sin() / center.latitude.to_radians().cos())
            .asin()
            .to_degrees();
        // A box crossing the 180 degree line would need two ranges, so search by latitude only.
        if center.longitude - delta >= -180.0 && center.longitude + delta <= 180.0 {
            min_longitude = center.longitude - delta;
            max_longitude = center.longitude + delta;
        }
    }

    BoundingBox {
        min_latitude,
        max_latitude,
        min_longitude,
        max_longitude,
    }
}

pub fn valid_lat_lon(latitude: f64, longitude: f64) -> bool {
    latitude.is_finite()
        && longitude.is_finite()
        && (-90.0..=90.0).contains(&latitude)
        && (-180.0..=180.0).contains(&longitude)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn contains_nearby_point() {
        let center = Point {
            latitude: 12.9716,
            longitude: 77.5946,
        };
        let nearby = Point {
            latitude: 12.9720,
            longitude: 77.5946,
        };
        assert!(contains(center, 100, nearby));
    }

    #[test]
    fn rejects_far_point() {
        let center = Point {
            latitude: 12.9716,
            longitude: 77.5946,
        };
        let far = Point {
            latitude: 12.9816,
            longitude: 77.5946,
        };
        assert!(!contains(center, 100, far));
    }

    fn in_box(bounds: BoundingBox, point: Point) -> bool {
        (bounds.min_latitude..=bounds.max_latitude).contains(&point.latitude)
            && (bounds.min_longitude..=bounds.max_longitude).contains(&point.longitude)
    }

    #[test]
    fn bounding_box_never_drops_a_point_in_range() {
        for (latitude, longitude) in [
            (0.0, 0.0),
            (19.0596, 72.8295),
            (-54.8, -68.3),
            (78.2, 15.6),
            (89.9999, 10.0),
            (-17.0, 179.9999),
            (-17.0, -179.9999),
        ] {
            let center = Point {
                latitude,
                longitude,
            };
            let bounds = bounding_box(center, 300.0);
            for lat_step in -40..=40 {
                for lon_step in -40..=40 {
                    let mut lon = longitude
                        + lon_step as f64 * 0.0001 / latitude.to_radians().cos().max(0.0001);
                    if lon > 180.0 {
                        lon -= 360.0;
                    } else if lon < -180.0 {
                        lon += 360.0;
                    }
                    let point = Point {
                        latitude: (latitude + lat_step as f64 * 0.0001).clamp(-90.0, 90.0),
                        longitude: lon,
                    };
                    if contains(center, 300, point) {
                        assert!(in_box(bounds, point), "{point:?} missing near {center:?}");
                    }
                }
            }
        }
    }

    #[test]
    fn bounding_box_excludes_far_points() {
        let center = Point {
            latitude: 19.0596,
            longitude: 72.8295,
        };
        let bounds = bounding_box(center, 300.0);
        for (latitude, longitude) in [(19.0696, 72.8295), (19.0596, 72.8395)] {
            assert!(!in_box(
                bounds,
                Point {
                    latitude,
                    longitude
                }
            ));
        }
    }
}
