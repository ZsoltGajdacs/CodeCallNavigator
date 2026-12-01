//! Editable Cargo configuration for the analysis confirmation dialog.
use codecallnavigator::discovery::CargoOptions;
use rune::TextEdit;

pub(crate) struct CargoDraft {
    pub(crate) features: TextEdit,
    pub(crate) target: TextEdit,
    pub(crate) no_default_features: bool,
}

impl CargoDraft {
    pub(super) fn new(options: &CargoOptions) -> Self {
        Self {
            features: TextEdit::new(options.features.join(", ")),
            target: TextEdit::new(options.target_triple.as_deref().unwrap_or_default()),
            no_default_features: options.no_default_features,
        }
    }

    pub(crate) fn settings(&self) -> anyhow::Result<Option<CargoOptions>> {
        let target = self.target.text.trim();
        let mut options = CargoOptions {
            features: self
                .features
                .text
                .split(|character: char| character.is_whitespace() || character == ',')
                .filter(|name| !name.is_empty())
                .map(ToOwned::to_owned)
                .collect(),
            no_default_features: self.no_default_features,
            target_triple: (!target.is_empty()).then(|| target.to_owned()),
        };
        options.normalize()?;
        Ok((options != CargoOptions::default()).then_some(options))
    }
}
