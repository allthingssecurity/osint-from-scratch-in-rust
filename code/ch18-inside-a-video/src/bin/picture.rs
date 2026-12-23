use inside_a_video::dot;

fn main() {
    let video = std::fs::read("videos/message.grey").expect("I can't open the pictures");
    let mut paper = std::fs::read("pictures/paper.bmp").expect("I can't open the paper");
    let n = 45;
    for y in 0..180 {
        for x in 0..320 {
            let grey = video[n * 3600 + y / 4 * 80 + x / 4];
            let place = dot(&paper, x, y);
            paper[place] = grey;
            paper[place + 1] = grey;
            paper[place + 2] = grey;
        }
    }
    std::fs::write("pictures/picture.bmp", paper).expect("I can't save the picture");
    println!("Done. Picture {n} is picture.bmp.");
}
