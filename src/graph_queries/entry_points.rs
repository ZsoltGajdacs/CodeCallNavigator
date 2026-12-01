//! Translate typed CLI entry-point results into canvas inputs.
use super::*;
use codecallnavigator::query::{EntryPointFocusResult, EntryPointSelection};
use projection::entry_points;

impl GraphQueries {
    pub(crate) fn entry_focus(
        &self,
        selection: EntryPointSelection,
        filter: &Filter,
        cancel: &AtomicBool,
    ) -> Result<projection::GraphView> {
        let result: EntryPointFocusResult = self.entry_request(selection, filter, cancel)?;
        result
            .focus
            .map(|focus| entry_points::focus(&self.graph, focus))
            .transpose()
            .map(Option::unwrap_or_default)
    }

    pub(crate) fn entry_request<T: serde::de::DeserializeOwned>(
        &self,
        selection: EntryPointSelection,
        filter: &Filter,
        cancel: &AtomicBool,
    ) -> Result<T> {
        self.semantic_result(
            Query::EntryPoints {
                selection,
                filter: filter.clone(),
            },
            cancel,
        )
    }
}
