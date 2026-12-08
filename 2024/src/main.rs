mod tasks;
use tracing_subscriber;

fn main() {
  tracing_subscriber::fmt::init();
  tasks::garden_groups::run();
}
