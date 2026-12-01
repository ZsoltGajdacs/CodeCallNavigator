//! State and cancellable jobs for the desktop connection catalogs.
use crate::{
    app::State,
    graph_queries::ConnectionListingScope,
    navigation::{GraphPresentation, ViewMode},
    projection::{self, GraphView},
};
use codecallnavigator::{
    architecture::style::{Group, Mode, Style},
    query::InvocationBoundaryRegion,
    search::ClassIdentity,
};
use rune::{Latest, Tx, Waker};
use std::{
    cell::Cell,
    ops::Range,
    rc::Rc,
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
    },
};

pub(crate) const SCROLL_KEY: &str = "connection-overview-scroll";
pub(crate) const CARD_GAP: f32 = 12.0;
pub(crate) const BOUNDARY_GRAPH_HEIGHT: f32 = 220.0;
const BOUNDARY_CAPTIONS_HEIGHT: f32 = 60.0;
const PREVIEW_BATCH: usize = 4;

pub(crate) fn boundary_row_height(zoom: f32) -> f32 {
    BOUNDARY_GRAPH_HEIGHT * zoom + BOUNDARY_CAPTIONS_HEIGHT + CARD_GAP
}

type Revision = (u64, u64);
type CatalogResult = Result<Catalog, String>;
type PreviewResult = Result<GraphView, String>;

pub(crate) struct Catalog {
    pub cards: Vec<Card>,
    pub empty: String,
    pub architecture_summary: Option<projection::architecture_boundaries::Summary>,
}

pub(crate) struct Card {
    pub key: String,
    pub target: Target,
    pub preview: Preview,
}

pub(crate) enum Target {
    Architecture {
        id: String,
        label: String,
        members: usize,
    },
    Entry(String),
    Boundary {
        gateway: ClassIdentity,
        members: usize,
    },
}

#[derive(Clone)]
pub(crate) enum PreviewRequest {
    Calls(Box<InvocationBoundaryRegion>),
    Architecture {
        mode: Mode,
        style: Style,
        group: String,
    },
}

pub(crate) enum Preview {
    Pending(PreviewRequest),
    Ready(Box<GraphView>),
    Failed(String),
}

impl Card {
    pub fn entry(symbol: String, view: GraphView) -> Self {
        Self {
            key: entry_key(&symbol),
            target: Target::Entry(symbol),
            preview: Preview::Ready(Box::new(view)),
        }
    }

    pub fn architecture(group: Group, style: Style, mode: Mode) -> Self {
        let key = architecture_key(&group.id);
        let preview = Preview::Pending(PreviewRequest::Architecture {
            mode,
            style,
            group: group.id.clone(),
        });
        Self {
            key,
            target: Target::Architecture {
                id: group.id,
                label: group.label,
                members: group.members.len(),
            },
            preview,
        }
    }

    pub fn boundary(region: InvocationBoundaryRegion) -> Self {
        let gateway = region.gateway.clone();
        let members = region.total_members;
        Self {
            key: boundary_key(&gateway),
            target: Target::Boundary { gateway, members },
            preview: Preview::Pending(PreviewRequest::Calls(Box::new(region))),
        }
    }
}

fn entry_key(symbol: &str) -> String {
    format!("overview-entry-{symbol}")
}

fn architecture_key(group: &str) -> String {
    format!("architecture-group-{group}")
}

fn boundary_key(gateway: &ClassIdentity) -> String {
    format!("overview-boundary-{}", projection::class_key(gateway))
}

#[derive(Default)]
pub(crate) struct Workspace {
    catalog: Latest<(Revision, CatalogResult)>,
    previews: Latest<(Revision, Vec<(usize, PreviewResult)>)>,
    cancel: Arc<AtomicBool>,
    pub cards: Vec<Card>,
    pub message: String,
    pub architecture_summary: Option<projection::architecture_boundaries::Summary>,
    visible: Range<usize>,
    positions: [Position; 2],
    offset: Rc<Cell<Option<[f32; 2]>>>,
    position_index: usize,
    preview_running: bool,
}

#[derive(Default)]
struct Position {
    anchor: Option<(u64, String)>,
    zoom: Option<f32>,
}

impl Workspace {
    pub(crate) fn observe_scroll(&self) -> impl Fn(rune::ScrollPos) + use<> {
        let offset = self.offset.clone();
        move |scroll| offset.set(Some(scroll.offset))
    }

    pub(crate) fn offset(&self) -> Option<[f32; 2]> {
        self.offset.get()
    }

    pub fn set_waker(&mut self, waker: Waker) {
        self.catalog.set_waker(waker.clone());
        self.previews.set_waker(waker);
    }

    pub fn stop(&mut self) {
        self.cancel.store(true, Ordering::Release);
        self.catalog.cancel();
        self.previews.cancel();
        self.preview_running = false;
    }

    fn can_prepare_previews(&self) -> bool {
        !self.preview_running && !self.visible.is_empty()
    }

    pub fn zoom(&self) -> f32 {
        self.positions[self.position_index].zoom.unwrap_or(1.0)
    }

    pub fn fit(&mut self) {
        self.positions[self.position_index].zoom = None;
    }

    pub fn magnify(&mut self, factor: f32) {
        self.positions[self.position_index].zoom = Some((self.zoom() * factor).clamp(0.4, 3.0));
    }
}

impl State {
    pub(crate) fn reveal_listing_entry_on_return(&mut self, symbol: &str) {
        self.remember_listing_entry(symbol);
        self.nav.set_listing_offset(None);
    }

    pub(crate) fn remember_listing_entry(&mut self, symbol: &str) {
        self.remember_listing_anchor(ViewMode::EntryPoints, entry_key(symbol));
    }

    pub(crate) fn remember_listing_boundary(&mut self, gateway: &ClassIdentity) {
        self.remember_listing_anchor(ViewMode::Boundaries, boundary_key(gateway));
    }

    pub(crate) fn remember_listing_architecture(&mut self, group: &str) {
        self.remember_listing_anchor(ViewMode::Boundaries, architecture_key(group));
    }

    fn remember_listing_anchor(&mut self, view: ViewMode, key: String) {
        if !matches!(self.nav.presentation(), GraphPresentation::Overview(_)) {
            let index = view.connection_index().unwrap();
            self.connection_listing.positions[index].anchor = Some((self.epoch, key));
        }
    }

    pub(crate) fn request_connection_listing(&mut self, mode: ViewMode) {
        let revision = (self.epoch, self.revision);
        let filter = self.nav.filter.clone();
        let scope = ConnectionListingScope {
            view: mode,
            architecture_mode: self.nav.boundary_style,
        };
        let queries = self.graph_queries();
        let metrics = if self.visible_revision.is_none() {
            self.analysis_metrics.clone()
        } else {
            None
        };
        let overview = &mut self.connection_listing;
        overview.position_index = mode.connection_index().unwrap();
        overview.offset = Rc::default();
        overview.cards.clear();
        overview.architecture_summary = None;
        overview.visible = 0..0;
        overview.message = match queries {
            Ok(queries) => {
                overview.cancel = Arc::new(AtomicBool::new(false));
                let cancel = overview.cancel.clone();
                overview.catalog.request((), move |()| {
                    let _scope = metrics
                        .as_ref()
                        .map(codecallnavigator::metrics::Metrics::enter);
                    let _timer = codecallnavigator::metrics::stage("initial_layout");
                    let result = queries
                        .listing_catalog(scope, &filter, &cancel)
                        .map_err(|error| format!("{error:#}"));
                    (revision, result)
                });
                "Loading listing…".into()
            }
            Err(error) => error,
        };
        self.replace_graph_view(GraphView::default());
    }

    pub(crate) fn set_listing_visible_rows(&mut self, range: Range<usize>) -> bool {
        let closed = matches!(
            self.ui.overlay,
            Some(crate::presentation::Overlay::WithinClass(
                crate::presentation::WithinClassTarget::Listing { row, .. }
            )) if !range.contains(&row)
        ) && self.dismiss_within_class();
        self.connection_listing.visible = range;
        self.request_visible_previews();
        closed
    }

    fn request_visible_previews(&mut self) {
        let overview = &self.connection_listing;
        if self.closing || !overview.can_prepare_previews() {
            return;
        }
        let nearby = overview
            .visible
            .end
            .saturating_add(2)
            .min(overview.cards.len());
        let indices = overview.visible.clone().chain(overview.visible.end..nearby);
        let pending = indices
            .filter_map(|index| {
                let card = overview.cards.get(index)?;
                match &card.preview {
                    Preview::Pending(request) => Some((index, request.clone())),
                    _ => None,
                }
            })
            .take(PREVIEW_BATCH)
            .collect::<Vec<_>>();
        if pending.is_empty() {
            return;
        }
        let Ok(queries) = self.graph_queries() else {
            return;
        };
        let revision = (self.epoch, self.revision);
        let dot = self.runtime.as_ref().map(|runtime| runtime.dot.clone());
        let filter = self.nav.filter.clone();
        let cancel = overview.cancel.clone();
        self.connection_listing.preview_running = true;
        self.connection_listing
            .previews
            .request(pending, move |pending| {
                let results = pending
                    .into_iter()
                    .take_while(|_| !cancel.load(Ordering::Acquire))
                    .map(|(index, request)| {
                        let preview = match request {
                            PreviewRequest::Calls(region) => {
                                queries.boundary_preview(*region, &filter, &cancel)
                            }
                            PreviewRequest::Architecture { mode, style, group } => queries
                                .architecture(mode, &filter, &cancel)
                                .and_then(|query| query.preview(&group, style)),
                        };
                        let preview = preview
                            .and_then(|view| {
                                crate::jobs::layout_graph(view, dot.as_deref(), &cancel)
                            })
                            .map_err(|error| format!("{error:#}"));
                        (index, preview)
                    })
                    .collect();
                (revision, results)
            });
    }
}

pub(crate) fn poll(state: &mut State, tx: &mut Tx) -> bool {
    if state.closing || !state.in_connection_listing() {
        return false;
    }
    let revision = (state.epoch, state.revision);
    poll_catalog(state, tx, revision) | poll_previews(state, revision)
}

fn poll_catalog(state: &mut State, tx: &mut Tx, revision: Revision) -> bool {
    let Some((stamp, result)) = state.connection_listing.catalog.take() else {
        return false;
    };
    if stamp != revision {
        return false;
    }
    crate::jobs::finish_initial_metrics(state);
    match result {
        Ok(catalog) => install_catalog(state, tx, revision, catalog),
        Err(error) => {
            state.connection_listing.message = format!("Could not load the listing. {error}");
        }
    }
    true
}

fn install_catalog(state: &mut State, tx: &mut Tx, revision: Revision, catalog: Catalog) {
    let listing = &mut state.connection_listing;
    listing.cards = catalog.cards;
    listing.message = catalog.empty;
    listing.architecture_summary = catalog.architecture_summary;
    let y = listing.restore_position(state.nav.listing_offset(), revision.0, tx);
    state.visible_revision = Some(revision);
    if state.nav.view == ViewMode::Boundaries {
        // Rune can reuse the same visible-range report when returning to a listing.
        // Seed its fixed-height rows before waiting for subsequent scroll feedback.
        let height = (state.viewport[1] - state.ui.canvas_bottom_inset).max(1.0);
        listing.seed_boundary_rows(y, height);
        state.request_visible_previews();
    }
}

impl Workspace {
    fn seed_boundary_rows(&mut self, y: f32, height: f32) {
        let row = boundary_row_height(self.zoom());
        let count = self.cards.len();
        let y = y.clamp(0.0, (count as f32 * row - height).max(0.0));
        let first = (y / row) as usize;
        let end = ((y + height) / row).ceil() as usize;
        self.visible = first..end.min(count);
    }

    fn restore_position(&self, offset: Option<[f32; 2]>, epoch: u64, tx: &mut Tx) -> f32 {
        let position = &self.positions[self.position_index];
        if let Some([x, y]) = offset {
            tx.scroll_to_instant(SCROLL_KEY, x, y);
            return y;
        }
        let anchor = position
            .anchor
            .as_ref()
            .filter(|(stamp, _)| *stamp == epoch)
            .and_then(|(_, key)| {
                self.cards
                    .iter()
                    .enumerate()
                    .find(|(_, card)| &card.key == key)
            });
        match anchor {
            Some((
                index,
                Card {
                    target: Target::Boundary { .. },
                    ..
                },
            )) => {
                let y = (index as f32 * boundary_row_height(self.zoom()) - CARD_GAP).max(0.0);
                tx.scroll_to_instant(SCROLL_KEY, 0.0, y);
                y
            }
            Some((_, card)) => {
                tx.scroll_key_to(card.key.clone(), CARD_GAP);
                0.0
            }
            None => {
                tx.scroll_to_instant(SCROLL_KEY, 0.0, 0.0);
                0.0
            }
        }
    }
}

fn poll_previews(state: &mut State, revision: Revision) -> bool {
    let overview = &mut state.connection_listing;
    let Some((stamp, results)) = overview.previews.take() else {
        return false;
    };
    if stamp != revision {
        return false;
    }
    overview.preview_running = false;
    for (index, result) in results {
        overview.cards[index].preview = match result {
            Ok(view) => Preview::Ready(Box::new(view)),
            Err(error) => Preview::Failed(error),
        };
    }
    state.request_visible_previews();
    true
}
