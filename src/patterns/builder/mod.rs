use crate::patterns::builder::components::{CarType, Engine, GpsNavigator, Transmission};

pub mod components;
pub mod concreate;
pub mod director;
pub mod products;

pub trait Builder {
    type OutputType;
    fn set_car_type(&mut self, car_type: CarType);
    fn set_seats(&mut self, seats: u16);
    fn set_engine(&mut self, engine: Engine);
    fn set_transmission(&mut self, transmission: Transmission);
    fn set_gps_navigator(&mut self, gps_navigator: GpsNavigator);
    fn build(self) -> Self::OutputType;
}
