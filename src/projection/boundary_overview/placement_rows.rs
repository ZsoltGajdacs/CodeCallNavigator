//! Measure, wrap, and place deterministic rows of rectangles.
use super::{Rect, check_cancel};
use anyhow::Result;
use std::sync::atomic::AtomicBool;

pub(super) struct Row {
    members: Vec<usize>,
    pub(super) size: [f32; 2],
}

pub(super) fn measure(members: &[usize], rectangles: &[Rect], gap: f32) -> Row {
    let mut width = gap * members.len().saturating_sub(1) as f32;
    let mut height = 0.0_f32;
    for &member in members {
        let [card_width, card_height] = rectangles[member].size;
        width += card_width;
        height = height.max(card_height);
    }
    Row {
        members: members.to_vec(),
        size: [width, height],
    }
}

pub(super) struct RowLayout {
    pub(super) width: f32,
    pub(super) start: [f32; 2],
    pub(super) column_gap: f32,
    pub(super) row_gap: f32,
}

impl RowLayout {
    pub(super) fn wrap(
        &self,
        members: &[usize],
        areas: &[Rect],
        cancel: &AtomicBool,
    ) -> Result<Vec<Row>> {
        let mut rows = Vec::new();
        let mut start = 0;
        let mut width = 0.0;
        let gap = self.column_gap;
        for (index, &member) in members.iter().enumerate() {
            check_cancel(cancel)?;
            let next = areas[member].size[0];
            if index > start && width + gap + next > self.width {
                rows.push(measure(&members[start..index], areas, gap));
                start = index;
            }
            width = if index == start {
                next
            } else {
                width + gap + next
            };
        }
        if start < members.len() {
            rows.push(measure(&members[start..], areas, gap));
        }
        Ok(rows)
    }

    pub(super) fn place(
        &self,
        rectangles: &mut [Rect],
        rows: &[Row],
        cancel: &AtomicBool,
    ) -> Result<f32> {
        let [left, mut y] = self.start;
        for row in rows {
            let mut x = left + (self.width - row.size[0]) / 2.0;
            for &member in &row.members {
                check_cancel(cancel)?;
                let card = &mut rectangles[member];
                card.origin = [x, y];
                x += card.size[0] + self.column_gap;
            }
            y += row.size[1] + self.row_gap;
        }
        Ok(y)
    }
}
