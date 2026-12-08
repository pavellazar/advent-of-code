mod tasks;
use tracing_subscriber;

fn main() {
  tracing_subscriber::fmt::init();
  tracing::info!("{:?}", tasks::most_least_ids::run());
  tracing::info!("{:?}", tasks::robot_distance::run());
  tracing::info!("{:?}", tasks::foggy_forest::run());
}
