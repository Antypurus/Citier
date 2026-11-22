use crate::log_parser::event_type::EventType;

pub struct WorldMarketPlacedEvent {
    timestamp: String,
    instance_id: u64,
    marker: u64,
    coordinate_x: f64,
    coordinate_y: f64,
}

impl WorldMarketPlacedEvent {
    pub fn from_fields(timestamp: &str, fields: &Vec<&str>) -> WorldMarketPlacedEvent {
        return WorldMarketPlacedEvent {
            timestamp: timestamp.parse().unwrap_or_default(),
            instance_id: fields[1].parse().unwrap_or_default(),
            marker: fields[2].parse().unwrap_or_default(),
            coordinate_x: fields[3].parse().unwrap_or_default(),
            coordinate_y: fields[4].parse().unwrap_or_default(),
        };
    }
}

impl ToString for WorldMarketPlacedEvent {
    fn to_string(&self) -> String {
        return format!("{} - {:?}: MarkerID:{} placed in {} at ({}, {})", &self.timestamp, EventType::WorldMarkerPlaced, self.marker, self.instance_id, self.coordinate_x, self.coordinate_y);
    }
}
