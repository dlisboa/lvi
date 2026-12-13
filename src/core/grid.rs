//! A grid of equal cells, filled by columns, with pages.
//!
//! The command-line completion shows its matches in a grid, as the prompt
//! of Helix does. The items go down the first column, then down the next
//! column, so `<Tab>` follows the eye:
//!
//! ```text
//! 0 3 6      rows = 3, cols = 3
//! 1 4 7
//! 2 5
//! ```
//!
//! When there are more columns than fit, the grid shows one page of
//! columns at a time. `Grid` is only geometry. The UI draws it, and the
//! command line moves the selection with it.

/// The shape of a grid of cells filled by columns. Each column is as wide
/// as its longest label.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Grid {
    /// The number of cells.
    pub len: usize,
    /// The rows in a column.
    pub rows: usize,
    /// The width of each column, with its padding.
    pub col_w: Vec<usize>,
    /// The first column of each page, and then the number of columns.
    page_start: Vec<usize>,
}

impl Grid {
    /// The grid for cells whose labels are `label_w` cells wide, in `width`
    /// cells, with at most `max_rows` rows. A column has one cell of padding
    /// on each side.
    ///
    /// The grid has the fewest rows with which all columns fit on one page.
    /// If they do not fit with `max_rows` rows, it has `max_rows` rows and
    /// several pages: each page has as many columns as fit.
    pub fn new(label_w: &[usize], width: usize, max_rows: usize) -> Grid {
        let len = label_w.len();
        let max_rows = max_rows.clamp(1, len.max(1));
        for rows in 1..=max_rows {
            let col_w = columns(label_w, rows);
            if col_w.iter().sum::<usize>() <= width {
                let total = col_w.len();
                return Grid {
                    len,
                    rows,
                    col_w,
                    page_start: vec![0, total],
                };
            }
        }
        let col_w = columns(label_w, max_rows);
        let page_start = pages_of(&col_w, width);
        Grid {
            len,
            rows: max_rows,
            col_w,
            page_start,
        }
    }

    /// The number of columns.
    pub fn total_cols(&self) -> usize {
        self.col_w.len()
    }

    /// How many pages of columns there are.
    pub fn pages(&self) -> usize {
        self.page_start.len() - 1
    }

    /// The columns of `page`, as a range.
    pub fn page_cols(&self, page: usize) -> std::ops::Range<usize> {
        let last = self.pages() - 1;
        let page = page.min(last);
        self.page_start[page]..self.page_start[page + 1]
    }

    /// The width of `page`, in cells.
    pub fn page_width(&self, page: usize) -> usize {
        self.col_w[self.page_cols(page)].iter().sum()
    }

    /// The width of the widest page.
    pub fn widest_page(&self) -> usize {
        (0..self.pages())
            .map(|p| self.page_width(p))
            .max()
            .unwrap_or(0)
    }

    /// The page that shows cell `index`.
    pub fn page_of(&self, index: usize) -> usize {
        let col = self.cell(index).0;
        (0..self.pages())
            .find(|&p| self.page_cols(p).contains(&col))
            .unwrap_or(0)
    }

    /// The column and the row of cell `index`.
    pub fn cell(&self, index: usize) -> (usize, usize) {
        (index / self.rows, index % self.rows)
    }

    /// The cell in column `col` and row `row`, if there is one.
    pub fn index(&self, col: usize, row: usize) -> Option<usize> {
        let index = col * self.rows + row;
        (row < self.rows && index < self.len).then_some(index)
    }

    /// The cell one column to the left, in the same row. The first column
    /// stays where it is.
    pub fn left(&self, index: usize) -> usize {
        let (col, row) = self.cell(index);
        match col.checked_sub(1) {
            Some(prev) => self.index(prev, row).unwrap_or(index),
            None => index,
        }
    }

    /// The cell one column to the right, in the same row. If the last
    /// column is shorter, it is its last cell. The last column stays where
    /// it is.
    pub fn right(&self, index: usize) -> usize {
        let (col, row) = self.cell(index);
        if col + 1 >= self.total_cols() {
            return index;
        }
        self.index(col + 1, row).unwrap_or(self.len - 1)
    }
}

/// The width of each column, when the cells go down `rows` rows.
fn columns(label_w: &[usize], rows: usize) -> Vec<usize> {
    label_w
        .chunks(rows)
        .map(|c| c.iter().max().copied().unwrap_or(0) + 2)
        .collect()
}

/// The first column of each page: a page takes columns while they fit in
/// `width`. A column wider than `width` has a page of its own. The last
/// item is the number of columns.
fn pages_of(col_w: &[usize], width: usize) -> Vec<usize> {
    let mut starts = vec![0];
    let mut used = 0;
    for (i, w) in col_w.iter().enumerate() {
        if used > 0 && used + w > width {
            starts.push(i);
            used = 0;
        }
        used += w;
    }
    starts.push(col_w.len());
    starts
}

#[cfg(test)]
mod tests {
    use super::*;

    /// `n` labels of `w` cells.
    fn same(n: usize, w: usize) -> Vec<usize> {
        vec![w; n]
    }

    #[test]
    fn few_items_make_one_row() {
        let g = Grid::new(&[2, 7, 11, 8], 60, 8);
        assert_eq!((g.rows, g.total_cols(), g.pages()), (1, 4, 1));
        assert_eq!(g.col_w, [4, 9, 13, 10]);
        assert_eq!(g.page_width(0), 36);
    }

    #[test]
    fn items_go_down_the_columns() {
        // 8 cells of 10 in 30: one row is 80 wide, two rows 40; three rows
        // (3 columns of 10) fit.
        let g = Grid::new(&same(8, 8), 30, 8);
        assert_eq!((g.rows, g.total_cols(), g.pages()), (3, 3, 1));
        assert_eq!(g.cell(0), (0, 0));
        assert_eq!(g.cell(2), (0, 2));
        assert_eq!(g.cell(3), (1, 0));
        assert_eq!(g.cell(7), (2, 1));
        assert_eq!(g.index(2, 1), Some(7));
        assert_eq!(g.index(2, 2), None, "the last column is short");
        assert_eq!(g.index(0, 3), None);
    }

    #[test]
    fn each_column_has_the_width_of_its_longest_label() {
        // Rows of 3: [3 20 4] [5 5 5] [30].
        let g = Grid::new(&[3, 20, 4, 5, 5, 5, 30], 65, 3);
        assert_eq!(g.rows, 3);
        assert_eq!(g.col_w, [22, 7, 32]);
    }

    #[test]
    fn too_many_rows_make_pages() {
        // 100 cells of 10 in 40: with 6 rows there are 17 columns.
        let g = Grid::new(&same(100, 8), 40, 6);
        assert_eq!((g.rows, g.total_cols()), (6, 17));
        assert_eq!(g.pages(), 5);
        assert_eq!(g.page_cols(0), 0..4);
        assert_eq!(g.page_cols(4), 16..17);
        assert_eq!(g.page_of(0), 0);
        assert_eq!(g.page_of(23), 0, "column 3 is the last of page 0");
        assert_eq!(g.page_of(24), 1);
        assert_eq!(g.page_of(99), 4);
        assert_eq!(g.widest_page(), 40);
    }

    #[test]
    fn pages_hold_as_many_columns_as_fit() {
        // Columns of 12, 12, 30, 12 in 40: [12 12] [30] [12].
        let mut labels = same(8, 10);
        labels[4] = 28;
        let g = Grid::new(&labels, 40, 2);
        assert_eq!(g.col_w, [12, 12, 30, 12]);
        assert_eq!(
            (g.page_cols(0), g.page_cols(1), g.page_cols(2)),
            (0..2, 2..3, 3..4)
        );
    }

    #[test]
    fn narrow_screens_keep_one_column() {
        let g = Grid::new(&same(5, 20), 10, 8);
        assert_eq!((g.rows, g.total_cols(), g.pages()), (5, 1, 1));
        let g = Grid::new(&same(30, 20), 10, 8);
        assert_eq!((g.rows, g.total_cols(), g.pages()), (8, 4, 4));
    }

    #[test]
    fn empty_and_zero_sizes_do_not_panic() {
        let g = Grid::new(&[], 0, 0);
        assert_eq!((g.rows, g.total_cols(), g.pages()), (1, 0, 1));
        assert_eq!(g.index(0, 0), None);
        assert_eq!(g.page_width(0), 0);
        let g = Grid::new(&[5], 0, 0);
        assert_eq!((g.rows, g.total_cols(), g.pages()), (1, 1, 1));
    }

    #[test]
    fn left_and_right_keep_the_row() {
        let g = Grid::new(&same(8, 8), 30, 8); // rows 3: [0 1 2][3 4 5][6 7]
        assert_eq!(g.right(1), 4);
        assert_eq!(g.right(4), 7);
        assert_eq!(g.left(7), 4);
        assert_eq!(g.left(4), 1);
        assert_eq!(g.left(1), 1, "the first column stays");
        assert_eq!(g.right(7), 7, "the last column stays");
        // From row 2 of the middle column to the short last column: its
        // last cell.
        assert_eq!(g.right(5), 7);
        assert_eq!(g.right(2), 5);
    }
}
