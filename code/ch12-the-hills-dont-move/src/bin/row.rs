fn main() {
    let heights = [900.0, 905.0, 960.0, 1020.0, 980.0, 1060.0, 1080.0, 1040.0];
    for i in 1..8 {
        let climb = (heights[i] - heights[0]) / i as f64;
        println!("{i} km: {} m high, climb {climb:.0}", heights[i]);
    }
}
