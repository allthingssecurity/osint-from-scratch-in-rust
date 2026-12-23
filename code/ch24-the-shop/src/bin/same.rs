use the_shop::best;

fn main() {
    let new = std::fs::read_to_string("data/city-wheel.txt").expect("I can't open the text");
    let sunny = std::fs::read_to_string("data/sunny-lane-2019.txt").expect("I can't open the text");
    let pedal = std::fs::read_to_string("data/pedal-house.txt").expect("I can't open the text");
    for sentence in new.lines() {
        println!("{:3} {:3}  {sentence}", best(sentence, &sunny), best(sentence, &pedal));
    }
}
