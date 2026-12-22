//! A palette with every colour passed through a function.

use crate::scene::palette::{Accents, Palette, Shell};
use crate::scene::raster::Rgb;

impl Palette {
    /// This palette with each colour replaced by `f` of it. Every colour goes
    /// through `f`, so a colour added to `Palette` fails to compile here until
    /// it is mapped too.
    pub fn map(&self, f: impl Fn(Rgb) -> Rgb) -> Palette {
        let a = self.accents;
        let s = self.shell;
        Palette {
            outside: f(self.outside),
            floor: f(self.floor),
            accents: Accents {
                research: f(a.research),
                design: f(a.design),
                dev: f(a.dev),
                test: f(a.test),
                review: f(a.review),
                idle: f(a.idle),
            },
            wall: f(self.wall),
            shell: Shell {
                tint: s.tint,
                floor_alt: f(s.floor_alt),
                seam: f(s.seam),
                dado: f(s.dado),
                trim: f(s.trim),
                wall_alt: f(s.wall_alt),
                rug: f(s.rug),
                rug_edge: f(s.rug_edge),
                iron: f(s.iron),
                fire: s.fire.map(&f),
            },
            mat: f(self.mat),
            frame: f(self.frame),
            glass: f(self.glass),
            wood: f(self.wood),
            desk: f(self.desk),
            leg: f(self.leg),
            metal: f(self.metal),
            dark: f(self.dark),
            paper: f(self.paper),
            print: f(self.print),
            screen: f(self.screen),
            upholstery: f(self.upholstery),
            mug: f(self.mug),
            coffee: f(self.coffee),
            tablet: f(self.tablet),
            books: self.books.map(&f),
            flasks: self.flasks.map(&f),
            code: self.code.map(&f),
            ink: self.ink.map(&f),
            on: f(self.on),
            fail: f(self.fail),
            alert: f(self.alert),
            green: f(self.green),
            marquee: f(self.marquee),
            lit: f(self.lit),
            highlight: f(self.highlight),
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::scene::palette::Palette;
    use crate::scene::theme::THEMES;

    #[test]
    fn the_identity_gives_the_same_palette() {
        for theme in THEMES {
            assert_eq!(theme.palette.map(|c| c), theme.palette);
        }
    }

    #[test]
    fn every_colour_goes_through_the_function() {
        let p = Palette::STANDARD;
        let flipped = p.map(|(r, g, b)| (255 - r, 255 - g, 255 - b));

        assert_eq!(flipped.shell.fire[2], (0, 23, 115));
        assert_eq!(flipped.accents.idle, (35, 115, 165));
        assert_eq!(flipped.highlight, (159, 31, 183));
        assert_eq!(flipped.shell.tint, p.shell.tint);
    }
}
