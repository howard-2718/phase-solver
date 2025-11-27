mod globals;

mod hardware;
mod solver;

use clap::Parser;

use hardware::board::Board;
use solver::hat::Hat;
use solver::Point;

#[derive(Parser, Debug)]
struct Args {
    // Argument parser for z, the height from the transducers to the reflecting plate
    #[arg(short, long, default_value_t = 0.16)]
    z: f32,
}

#[tokio::main]
async fn main() {
    // Read argument parser for `z` value
    let args = Args::parse();

    let mut board = Board::new().unwrap();

    // Perform board calibration
    board.set_preset_calibration();
    board.calibrate();

    // Initialize HAT algorithm, without the `sonic_surface` argument
    let hat = Hat::new(256.0, args.z, false);

    println!("Ready for position messages!");
    println!("The expected vertical distance from the transducers to the reflecting plate is {} metres.", args.z);

    // Read and execute position messages
    let pt = Point::new(0.08, 0.08, args.z / 2.0);
    let control_points = vec![pt];

    let phases: Vec<f32> = hat.run_hat(&control_points);

    println!("Computed phases!");
    println!("{:?}", phases);

    board.set_frame(&phases);
}
