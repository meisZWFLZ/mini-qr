/// Square black and white canvas
pub struct Canvas<const W: usize> {
    /// Outer array is rows, inner array is columns
    data: [[bool; W]; W],
}

impl<const W: usize> Canvas<W> {
    pub const WIDTH: usize = W;
    pub const HEIGHT: usize = W;

    pub fn empty() -> Self {
        Canvas {
            data: [[false; W]; W],
        }
    }
}

impl<const W: usize> core::ops::Index<(usize, usize)> for Canvas<W> {
    type Output = bool;

    fn index(&self, index: (usize, usize)) -> &Self::Output {
        &self.data[index.0][index.1]
    }
}

impl<const W: usize> core::ops::IndexMut<(usize, usize)> for Canvas<W> {
    fn index_mut(&mut self, index: (usize, usize)) -> &mut Self::Output {
        &mut self.data[index.0][index.1]
    }
}

#[cfg(not(feature = "no_std"))]
impl<const W: usize> Canvas<W> {
    pub fn to_string(&self) -> String {
        let mut s = String::new();
        for row in 0..W {
            for col in 0..W {
                // Each pixel is represented by two characters for better aspect ratio
                for _ in 0..2 {
                    s.push(if self.data[row][col] { '█' } else { ' ' });
                }
            }
            s.push('\n');
        }
        s
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[cfg(not(feature = "no_std"))]
    #[test]
    fn print_canvas() {
        let mut canvas = Canvas::<4>::empty();

        canvas[(0, 0)] = true;
        canvas[(1, 2)] = true;
        canvas[(2, 2)] = true;
        canvas[(3, 3)] = true;

        println!("{}", canvas.to_string());
    }
}
