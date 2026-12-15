//! The picture module as a `ModuleCore` for `fs_rpc::Guarded`: the forms `rows` and `single-record`, and the commands
//! `picture.list`, `picture.get`, `picture.create`, `picture.update`, `image.attach`, `image.remove`, and nothing else.
//!
//! Pattern: Adapter - binds `FormSource` (`page`, `invoke`) to the port `Pictures` (generic, so any store that meets the kit runs the
//! very same core). The order check -> change -> report stands once in `Guarded<PictureCore>`. Deviation: nothing can be taken back
//! yet (delete and restore come with the trash over the activity log): `changes` is empty and `command_of` names nothing, so the
//! door answers `unknown-change` to every revert. Rights are asked by `Guarded` and, once more before any read, by `page`.

#![allow(clippy::result_large_err)] // `Refusal` is the one refusal type of the contract `ModuleCore`
#![allow(clippy::unused_async_trait_impl)] // the trait is async, some methods have nothing to await

use fs_kernel_interfaces::module::{
    Applied, Blob, ChangeFeed, ChangePage, ChangesQuery, ClearedRevert, Context, Declaration,
    ModuleCore, ModuleRead, Page, PageQuery, Refusal, RightsRules, StepRef, kinds,
};
use fs_kernel_interfaces::object::Stamped;
use fs_kernel_module::{CommandKind, declaration, read_commands};
use fs_kernel_types::{PageCursor, Utc};
use fs_picture_module::{PictureId, PictureKinds, Pictures};

use crate::catalog::COMMANDS;
use crate::errors::through;
use crate::forms::{
    COMMAND_CREATE, COMMAND_GET, COMMAND_IMAGE_ATTACH, COMMAND_IMAGE_REMOVE, COMMAND_LIST,
    COMMAND_UPDATE, LEVEL, PROVIDER, Served, refuse, served,
};
use crate::limits::Limits;
use crate::rows::{row, whole};

/// The picture module over one store of works, the limits it keeps and the rules that say who may.
pub struct PictureCore<P> {
    pub(crate) pictures: P,
    pub(crate) kinds: PictureKinds,
    pub(crate) limits: Limits,
    rules: Box<dyn RightsRules>,
    declared: Declaration,
}

/// What `catalog/commands.json` declares.
fn declared() -> Declaration {
    // The list and the new work are about the set, a look-up and every change about one record.
    let commands = read_commands(COMMANDS, |key| match key {
        COMMAND_LIST | COMMAND_CREATE => CommandKind::Set,
        _ => CommandKind::Record,
    })
    .expect("the embedded commands.json reads");
    declaration(&commands).expect("the embedded commands.json declares every command completely")
}

impl<P: Pictures + 'static> PictureCore<P> {
    /// The module over `pictures` with these `limits`; `rules` say who may.
    #[must_use]
    pub fn new(
        pictures: P,
        kinds: PictureKinds,
        limits: Limits,
        rules: Box<dyn RightsRules>,
    ) -> Self {
        Self {
            pictures,
            kinds,
            limits,
            rules,
            declared: declared(),
        }
    }

    async fn rows_page(&self, q: &PageQuery) -> Result<Page, Refusal> {
        if !q.scope.is_empty() && q.scope != "all" {
            return Err(refuse(
                kinds::UNKNOWN_SCOPE,
                "the rows of this module have the scope \"all\" (or none)",
            ));
        }
        let after = match q.cursor.trim() {
            "" => None,
            c if c.parse::<usize>().is_ok() => Some(PageCursor(c.to_owned())),
            _ => {
                return Err(refuse(
                    kinds::BAD_ARGUMENTS,
                    "cursor: is the cursor of a page before",
                ));
            }
        };
        let listed = through(
            self.pictures
                .list(after, self.limits.page.of(q.limit))
                .await,
        )?;
        let mut page = Page::default();
        page.records = listed.items.iter().map(row).collect();
        if let Some(next) = listed.next {
            page.next = next.0;
        }
        page.may = vec![COMMAND_CREATE.to_owned()];
        Ok(page)
    }

    async fn record_page(&self, scope: &str) -> Result<Page, Refusal> {
        // A scope that is no id names no work: the same answer as an unknown id.
        let id =
            PictureId::parse(scope).map_err(|_| refuse(kinds::UNKNOWN_RECORD, "unknown-object"))?;
        let found = through(self.pictures.get(&id).await)?;
        let mut page = Page::default();
        page.records = vec![whole(&found)];
        page.total = Some(1);
        Ok(page)
    }
}

impl<P: Pictures + 'static> ModuleRead for PictureCore<P> {
    fn level(&self) -> u32 {
        LEVEL
    }

    fn provider(&self) -> &str {
        PROVIDER
    }

    fn rules(&self) -> &dyn RightsRules {
        self.rules.as_ref()
    }

    fn declared(&self) -> &Declaration {
        &self.declared
    }

    async fn page(&self, cx: &Context, q: PageQuery) -> Result<Page, Refusal> {
        let Some(form) = served(&q.form) else {
            return Err(refuse(
                kinds::UNKNOWN_FORM,
                "this module draws rows@1.0.0 and single-record@1.2.0",
            ));
        };
        if self.rules.hidden(cx, "", "").is_some() {
            return Ok(Page::default());
        }
        match form {
            Served::Rows => self.rows_page(&q).await,
            Served::Record => self.record_page(&q.scope).await,
        }
    }

    async fn blob(&self, _cx: &Context, _record: &str, _field: &str) -> Result<Blob, Refusal> {
        Err(refuse(
            kinds::UNSUPPORTED,
            "this module holds no bytes: the image is a stored file of the files module",
        ))
    }

    async fn changes(&self, _cx: &Context, _q: ChangesQuery) -> Result<ChangePage, Refusal> {
        Ok(ChangePage::default())
    }

    fn feed(&self, _sink: ChangeFeed) {
        // No change feed yet: the answer of a command tells the new record.
    }
}

impl<P: Pictures + 'static> ModuleCore for PictureCore<P> {
    async fn apply(&self, sent: &Stamped) -> Result<Applied, Refusal> {
        let c = &sent.command().what;
        match c.command.as_str() {
            COMMAND_LIST => self.list(c).await,
            COMMAND_GET => self.get(c).await,
            COMMAND_CREATE => self.create(c).await,
            COMMAND_UPDATE => self.update(c).await,
            COMMAND_IMAGE_ATTACH => self.image_attach(c).await,
            COMMAND_IMAGE_REMOVE => self.image_remove(c).await,
            other => Err(refuse(
                kinds::UNKNOWN_COMMAND,
                format!("no command {other:?}"),
            )),
        }
    }

    /// No command of this module can be taken back yet. The door gets no further than `command_of`, which names nothing.
    async fn revert(
        &self,
        _cleared: ClearedRevert<'_>,
        _step: StepRef,
        _at: Utc,
    ) -> Result<Applied, Refusal> {
        Err(refuse(
            kinds::NOT_REVERTIBLE,
            "taking back comes with the trash over the activity log",
        ))
    }

    /// No change is recorded with its command (`changes` is empty): `None` for every change and every caller.
    async fn command_of(&self, _cx: &Context, _change: &str) -> Result<Option<String>, Refusal> {
        Ok(None)
    }
}
