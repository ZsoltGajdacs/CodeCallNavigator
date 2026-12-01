//! Gather a trace's neighbors around the selected card using free rectangles.
use super::super::placement_members::FreeSpace;
use super::{GUTTER, Rect, Relationship, check_cancel};
use anyhow::Result;
use std::{collections::BTreeMap, sync::atomic::AtomicBool};

pub(super) struct Repack<'a> {
    pub(super) members: &'a [usize],
    pub(super) selected: usize,
    pub(super) related: &'a BTreeMap<usize, Relationship>,
    pub(super) area: Rect,
    pub(super) member_header: f32,
}

impl Repack<'_> {
    pub(super) fn apply(&self, cards: &mut [Rect], cancel: &AtomicBool) -> Result<()> {
        let anchor = cards[self.selected];
        let floor = self.area.origin[1] + self.member_header;
        let mut space = FreeSpace::new(floor);
        space.insert(anchor);
        let mut horizontal = [self.area.origin[0] + GUTTER, self.area.end(0) - GUTTER];
        for &member in self.members {
            check_cancel(cancel)?;
            let Some(&relationship) = self.related.get(&member) else {
                continue;
            };
            let card = &mut cards[member];
            let side = Side::of(*card, anchor, relationship);
            let desired = side.beside(*card, anchor);
            *card = space.place(desired, side.limits(desired, horizontal));
            horizontal[0] = horizontal[0].min(card.origin[0]);
            horizontal[1] = horizontal[1].max(card.end(0));
        }
        let mut displaced = Vec::new();
        for &member in self
            .members
            .iter()
            .filter(|&&member| member != self.selected && !self.related.contains_key(&member))
        {
            check_cancel(cancel)?;
            if !space.preserve(cards[member]) {
                displaced.push(member);
            }
        }
        for member in displaced {
            check_cancel(cancel)?;
            let card = &mut cards[member];
            *card = space.place(*card, [horizontal[0], horizontal[1] - card.size[0]]);
        }
        Ok(())
    }
}

enum Side {
    Left,
    Right,
}

impl Side {
    fn of(card: Rect, anchor: Rect, relationship: Relationship) -> Self {
        match (relationship.incoming, relationship.outgoing) {
            (true, false) => Self::Left,
            (false, true) => Self::Right,
            _ if card.origin[0] < anchor.origin[0] => Self::Left,
            _ => Self::Right,
        }
    }

    fn beside(&self, card: Rect, anchor: Rect) -> Rect {
        let x = match self {
            Self::Left => anchor.origin[0] - GUTTER - card.size[0],
            Self::Right => anchor.end(0) + GUTTER,
        };
        Rect {
            origin: [x, anchor.middle(1) - card.size[1] / 2.0],
            ..card
        }
    }

    fn limits(&self, desired: Rect, horizontal: [f32; 2]) -> [f32; 2] {
        let x = desired.origin[0];
        match self {
            Self::Left => [horizontal[0].min(x), x],
            Self::Right => [x, (horizontal[1] - desired.size[0]).max(x)],
        }
    }
}
