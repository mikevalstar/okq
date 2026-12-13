//! The filtered bundle view — the single seam where `.okqignore` takes effect.
//!
//! Every command loads its bundle through [`Corpus::load`] instead of
//! [`okf::Bundle::load`] directly. A `Corpus` pairs the loaded bundle with the
//! [`IgnoreSet`] for its tree and the set of *hidden* concept ids (those whose
//! file is excluded). Commands then enumerate concepts and resolve ids through
//! the corpus, so ignore filtering is applied once, here, rather than
//! re-implemented per command. okf stays unaware of exclusion (ADR-0006).

use std::collections::{BTreeMap, HashSet};
use std::path::Path;

use okf::{Bundle, Concept, ConceptId};

use crate::error::AppError;
use crate::ignore::IgnoreSet;

/// A loaded bundle plus its `.okqignore` filter.
pub struct Corpus {
    bundle: Bundle,
    // OKF 0.3 separates untyped Markdown from concepts. Keep those notes
    // queryable for older bundles and unversioned Markdown vaults.
    pub(crate) untyped: BTreeMap<ConceptId, Concept>,
    ignore: IgnoreSet,
    /// Ids of concepts excluded by `.okqignore` — *not in the bundle* for query
    /// purposes (they 404 on `get`, and links into them are dead).
    hidden: HashSet<ConceptId>,
}

impl Corpus {
    /// Loads the bundle at `dir`, then its `.okqignore` rules. With `no_ignore`,
    /// the ignore set is disabled and nothing is hidden — the full tree.
    pub fn load(dir: &Path, no_ignore: bool) -> Result<Corpus, AppError> {
        let bundle = Bundle::load(dir)?;
        let ignore = IgnoreSet::load(bundle.root(), no_ignore);
        let mut untyped = BTreeMap::new();
        if bundle.legacy_fallbacks_apply() {
            for file in bundle.non_concepts() {
                let path = &file.path;
                let Ok(id) = ConceptId::from_path(bundle.root(), path) else {
                    continue;
                };
                let text = std::fs::read_to_string(path).map_err(okf::BundleError::from)?;
                if let Ok(document) = okf::Document::parse(&text) {
                    untyped.insert(
                        id.clone(),
                        Concept {
                            id,
                            path: path.clone(),
                            document,
                        },
                    );
                }
            }
        }
        let hidden = bundle
            .concepts()
            .iter()
            .chain(untyped.values())
            .filter(|c| ignore.is_ignored(&c.path))
            .map(|c| c.id.clone())
            .collect();
        Ok(Corpus {
            bundle,
            untyped,
            ignore,
            hidden,
        })
    }

    /// The underlying bundle (full, unfiltered) — for root, links, and metadata.
    pub fn bundle(&self) -> &Bundle {
        &self.bundle
    }

    /// The `.okqignore` set for this bundle.
    pub fn ignore(&self) -> &IgnoreSet {
        &self.ignore
    }

    /// The hidden concept ids, for graph building (edges into these are dead).
    pub fn hidden(&self) -> &HashSet<ConceptId> {
        &self.hidden
    }

    /// `true` if a concept is excluded by `.okqignore`.
    pub fn is_hidden(&self, id: &ConceptId) -> bool {
        self.hidden.contains(id)
    }

    /// The visible concepts, in okf's path order (ignored ones removed).
    pub fn concepts(&self) -> impl Iterator<Item = &Concept> {
        let typed = self.bundle.concepts().iter();
        let (direct, merged) = if self.untyped.is_empty() {
            (Some(typed), Vec::new())
        } else {
            let mut merged: Vec<_> = typed.chain(self.untyped.values()).collect();
            merged.sort_by_key(|c| &c.path);
            (None, merged)
        };
        direct
            .into_iter()
            .flatten()
            .chain(merged)
            .filter(|c| !self.hidden.contains(&c.id))
    }

    /// `true` if a visible concept with this id exists.
    pub fn contains(&self, id: &ConceptId) -> bool {
        self.get(id).is_some()
    }

    /// Looks up a visible concept by id; `None` if absent or hidden.
    pub fn get(&self, id: &ConceptId) -> Option<&Concept> {
        if self.hidden.contains(id) {
            return None;
        }
        self.bundle.get(id).or_else(|| self.untyped.get(id))
    }
}
