"""Figure 5.2: photos/tree.jpg and photos/tree-morning.jpg side by side, only made smaller.
Run it from the chapter's folder, after `cargo run -q --bin trick`: python3 ../tools/make-ch05-pair.py
It needs the program magick (ImageMagick)."""
import subprocess
subprocess.run(["magick", "(", "photos/tree.jpg", "-resize", "590x", ")", "(", "-size", "20x10", "xc:white", ")",
                "(", "photos/tree-morning.jpg", "-resize", "590x", ")", "+append", "-strip", "-quality", "88",
                "../../figures/fig-05-2-pair.jpg"], check=True)
