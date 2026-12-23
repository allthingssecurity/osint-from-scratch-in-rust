//! The tools for the last case. Nearly all of them come from earlier chapters. Only the joining is new.
pub mod log;
pub mod photo;
pub mod picture;
pub mod sha256;
pub mod shadow;
pub mod sound;
pub mod video;
pub mod windows;

#[cfg(test)]
mod tests {
    use crate::{log, photo, picture, shadow, sha256, sound, video, windows};

    fn read(name: &str) -> Vec<u8> {
        std::fs::read(name).unwrap()
    }

    /// The beats where a row says yes.
    fn beats(row: &[bool]) -> Vec<usize> {
        (0..row.len()).filter(|n| row[*n]).collect()
    }

    fn differ(a: &str, b: &str) -> usize {
        picture::count_different(&picture::answers(&read(a)), &picture::answers(&read(b)))
    }

    #[test]
    fn the_fingerprint_is_still_the_right_one() {
        assert_eq!(sha256::fingerprint(b"abc")[..4], [0xba, 0x78, 0x16, 0xbf]);
        assert_eq!(sha256::fingerprint(&read("evidence/photo.jpg"))[..4], [0xc9, 0xf9, 0xa6, 0x2c]);
        log::print_fingerprint(b"abc");
    }

    #[test]
    fn the_notes_of_the_photos() {
        let file = read("evidence/photo.jpg");
        let notes = &file[photo::find_notes(&file)..];
        let date = photo::find(notes, photo::find(notes, 8, 34665), 36867);
        assert!(notes[date..].starts_with(b"2026:12:31 14:36:00"));
        let list = photo::find(notes, 8, 34853);
        assert!((photo::degrees(notes, photo::find(notes, list, 2)) - 12.9971).abs() < 0.00001);
        assert!((photo::degrees(notes, photo::find(notes, list, 4)) - 77.6662).abs() < 0.00001);
        assert_eq!(photo::find_notes(&read("evidence/photo-2.jpg")), 0);
    }

    #[test]
    fn one_photo_twice_and_not_in_the_box() {
        assert_eq!(differ("evidence/photo.bmp", "evidence/photo-2.bmp"), 2);
        let box_counts = [1, 2, 3, 4, 5, 6].map(|n| differ("evidence/photo.bmp", &format!("box/box-{n}.bmp")));
        assert_eq!(box_counts, [30, 28, 22, 10, 32, 41]);
    }

    /// The table in chapter 11 has no line for 31 December. The better formula in code/tools gives -23.08 degrees and 2.9 minutes.
    #[test]
    fn the_shadow_fits_the_notes() {
        let long = |minutes| shadow::shadow(shadow::LAMP, shadow::sun_at_lamp(minutes, -23.1, 3.0));
        let measured = shadow::apart(0.0, 0.0, 1.5, 1.7);
        assert!((measured - long(14 * 60 + 36)).abs() < 0.02);
        assert!(long(14 * 60 + 20) < 2.1 && long(14 * 60 + 45) > 2.4); // the edges of the window
        assert!(shadow::sun_east(876.0, 3.0) < shadow::EAST); // the shadow falls to the east
    }

    #[test]
    fn the_day_of_the_video() {
        let file = read("evidence/video.mp4");
        let notes = video::find(&file, video::find(&file, 0, "moov") + 8, "mvhd");
        let made = video::number(&file, notes + 12, 4);
        assert_eq!(video::date(made), [31, 12, 2026, 9, 2]);
        assert_eq!(video::date(made + 19800), [31, 12, 2026, 14, 32]);
    }

    #[test]
    fn four_splashes_and_twice_four_crashes() {
        let splash = video::splashes(&read("evidence/video.grey"));
        let near = sound::bangs(&read("evidence/video.wav"));
        let far = sound::bangs(&read("evidence/sound.wav"));
        assert_eq!(beats(&splash), [60, 83, 131, 170]);
        assert_eq!(beats(&near), [65, 88, 136, 175]);
        assert_eq!(beats(&far), [101, 124, 172, 211]);
        for gap in 0..125 {
            assert_eq!(sound::pairs(&splash, &near, gap) == 4, gap == 5);
            assert_eq!(sound::pairs(&near, &far, gap) == 4, gap == 36);
        }
        // The script puts the camera 70 metres away. The gap lies between 5 and 7 beats.
        assert!(5.0 / 25.0 * 343.0 < 70.0 && 70.0 < 7.0 / 25.0 * 343.0);
    }

    /// Everywhere else, the brightness goes up by less than 0.2.
    #[test]
    fn the_limit_for_a_splash_is_far_from_both_sides() {
        let file = read("evidence/video.grey");
        for n in 1..250 {
            let step = video::brightness(&file, n) - video::brightness(&file, n - 1);
            assert!(if [60, 83, 131, 170].contains(&n) { step > 1.8 } else { step < 0.2 });
        }
    }

    #[test]
    fn the_other_phone_has_its_own_noise() {
        let (near, far) = (read("evidence/video.wav"), read("evidence/sound.wav"));
        assert_eq!(sound::same_side(&near, 8000, &near, 8000), 100);
        for start in 8000 + 35 * 320..8000 + 37 * 320 {
            assert!((45..56).contains(&sound::same_side(&near, 8000, &far, start)));
        }
    }

    #[test]
    fn the_windows_meet_at_14_32() {
        let text = std::fs::read_to_string("windows.txt").unwrap();
        assert_eq!((windows::latest_start(&text), windows::earliest_end(&text)), (1432, 1432));
    }

    /// The answers to 29.Y1 and 29.Y2.
    #[test]
    fn the_pier_was_not_repaired() {
        let new = "your-turn/repaired.bmp";
        assert_eq!(differ(new, "box/box-4.bmp"), 1);
        for n in [1, 2, 3, 5, 6] {
            assert!(differ(new, &format!("box/box-{n}.bmp")) > 5);
        }
        let measured = shadow::apart(0.0, 0.0, 1.1, 1.0);
        assert!((measured - 1.49).abs() < 0.01);
        let at_ten = shadow::shadow(shadow::LAMP, shadow::sun_at_lamp(600, -23.1, 3.0));
        assert!((at_ten - 2.4).abs() < 0.01);
    }
}
