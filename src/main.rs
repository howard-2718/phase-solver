mod globals;

mod hardware;
mod solver;

use clap::Parser;
use csv::ReaderBuilder;
use std::hint::spin_loop;
use tokio::time::{Duration, Instant};

use hardware::board::Board;
use solver::hat::Hat;
use solver::Point;

#[derive(Parser, Debug)]
struct Args {
    // Argument parser for z, the height from the transducers to the reflecting plate
    #[arg(short, long, default_value_t = 0.16)]
    z: f32,

    #[arg(short, long, default_value_t = String::from("test"))]
    csv: String,
}

#[tokio::main]
async fn main() {
    // Read argument parser for `z` value
    let args = Args::parse();

    let base = env!("CARGO_MANIFEST_DIR");
    let filename = format!("{}/pos/{}.csv", base, args.csv);

    // Initialize and calibrate board
    let mut board = Board::new().unwrap();
    board.set_preset_calibration();
    board.calibrate();

    // Initialize HAT algorithm
    let hat = Hat::new(256.0, args.z, false);

    println!("Ready for position messages!");
    println!("The expected vertical distance from the transducers to the reflecting plate is {} metres.", args.z);

    println!("");
    println!("Loading trajectory data from {}...", filename);

    // Read trajectory CSV file
    let mut reader = ReaderBuilder::new().has_headers(true).from_path(&filename).expect("Could not open trajectory data file!");

    // Define a "frame", containing a time value and transducer phase data
    #[derive(Debug)]
    struct Frame {
        t: f32,
        x: f32,
        y: f32,
        z: f32,
        phases: Vec<f32>,
    }

    let mut frames: Vec<Frame> = Vec::new();

    for result in reader.records() {
        let rec = result.expect("Could not parse trajectory data!");

        let t: f32 = rec[0].parse().unwrap();
        let x: f32 = rec[1].parse().unwrap();
        let y: f32 = rec[2].parse().unwrap();
        let z_raw: f32 = rec[3].parse().unwrap();

        let z: f32 = z_raw * args.z;

        let pt = Point::new(x, y, z);
        let phases = hat.run_hat(&vec![pt]);

        frames.push(Frame { t, x, y, z, phases });
    }

    println!("Loaded {} frames", frames.len());
    println!("Starting playback...");

    // Initialize timing
    let t0 = Instant::now();

    // Read and execute position messages
    for frame in frames {
        let deadline = t0 + Duration::from_secs_f32(frame.t);

        // Busy-wait until exact moment
        while Instant::now() < deadline {
            spin_loop();
        }

        let debug = Instant::now() - t0;
        println!("Sent a frame ({:.5}, {:.5}, {:.5}) at t = {:.5} s", frame.x, frame.y, frame.z, debug.as_secs_f32());

        board.set_frame(&frame.phases);
    }

    println!("Playback complete.");
}
