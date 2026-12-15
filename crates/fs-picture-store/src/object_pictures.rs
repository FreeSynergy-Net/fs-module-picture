//! The port `Pictures` over any store of `fs-objects`.
//!
//! Pattern: Repository (over the object model) - the compare-and-set of every write is the `expect` of the store's `write_by`,
//! so a revision is never kept twice. The record is the one `content` form of the module crate. Deviation: the object store
//! stamps its own clock, so `updated` is the time of the store.
//! Privacy: the object model has no query by owner, so the store reads the objects of the context `picture` and keeps only those
//! whose `owner` is the person it acts for; no row of another person leaves this file, and a refusal is a code and nothing else.

use std::sync::Arc;

use async_trait::async_trait;
use fs_kernel_decision::{Needed, Pending, Ruling};
use fs_kernel_types::variants::ObjectName;
use fs_kernel_types::{FileRef, Page, PageCursor, Revision, Utc};
use fs_objects::{By, Envelope, Order, Outcome, Query, Store, StoredObject, Write};
use fs_picture_module::content::{CONTEXT, MEDIA_TYPE, from_value, to_value};
use fs_picture_module::{
    ImageName, ImageRecord, Picture, PictureCode, PictureId, PictureKinds, Pictures, Refusal,
    StatByRef, StoredPicture, Verdict,
};

/// The works of one person in an object store; every call acts as `by` and sees only what `by.owner` owns.
pub struct ObjectPictures<S> {
    store: Arc<S>,
    by: By,
    kinds: PictureKinds,
    files: Arc<dyn StatByRef>,
}

/// Why a call stops: a no with its code, or a backend that could not answer (never with its text).
enum Stop {
    No(PictureCode),
    Unavailable,
}

type Done<T> = Result<T, Stop>;

fn verdict<T>(done: Done<T>) -> Verdict<T> {
    match done {
        Ok(result) => Ruling::Yes(result),
        Err(Stop::No(code)) => Ruling::No(Refusal::new(code)),
        Err(Stop::Unavailable) => Ruling::NotYet(Pending::missing(Needed::unreadable())),
    }
}

fn no<T>(code: PictureCode) -> Done<T> {
    Err(Stop::No(code))
}

fn stop_of(why: &fs_objects::Error) -> Stop {
    match why {
        fs_objects::Error::NotFound(_) => Stop::No(PictureCode::UnknownObject),
        _ => Stop::Unavailable,
    }
}

fn refused<T>(verdict: Verdict<T>) -> Done<T> {
    match verdict {
        Ruling::Yes(result) => Ok(result),
        Ruling::No(refusal) => no(refusal.picture_code()),
        Ruling::Nothing | Ruling::NotYet(_) => Err(Stop::Unavailable),
    }
}

impl<S: Store> ObjectPictures<S> {
    /// The pictures in `store`, written as `by` (the actor and the owner of what is made), with the kinds it can read back and
    /// the seam to the files of that same person.
    #[must_use]
    pub fn new(store: Arc<S>, by: By, kinds: PictureKinds, files: Arc<dyn StatByRef>) -> Self {
        Self {
            store,
            by,
            kinds,
            files,
        }
    }

    fn owned(&self, object: &StoredObject) -> bool {
        object.envelope.context.as_deref() == Some(CONTEXT)
            && object.owner.as_ref() == Some(&self.by.owner)
    }

    async fn read(&self, id: &PictureId) -> Done<StoredObject> {
        let object_id = id
            .to_string()
            .parse()
            .map_err(|_| Stop::No(PictureCode::UnknownObject))?;
        self.store
            .get(object_id)
            .await
            .map_err(|e| stop_of(&e))?
            .filter(|object| self.owned(object))
            .ok_or(Stop::No(PictureCode::UnknownObject))
    }

    fn stored(&self, object: &StoredObject) -> Done<StoredPicture> {
        let (picture, image) = from_value(&object.envelope.name, &object.content, &self.kinds)
            .map_err(|refusal| Stop::No(refusal.picture_code()))?;
        let id = PictureId::parse(&object.envelope.id.to_string())
            .map_err(|_| Stop::No(PictureCode::BadRecord))?;
        let depiction = ObjectName::parse(&format!("picture.{id}"))
            .ok()
            .and_then(|name| picture.depiction(name).ok().flatten());
        Ok(StoredPicture {
            id,
            revision: Revision(object.rev),
            updated: Utc::from_millis(object.envelope.updated.timestamp_millis()),
            picture,
            image,
            depiction,
        })
    }

    async fn write(&self, object: StoredObject, expect: Option<u64>) -> Done<Outcome> {
        self.store
            .write_by(&self.by, vec![Write::Put { object, expect }])
            .await
            .map_err(|e| stop_of(&e))
    }

    /// Writes `object` at `expect` and reads the work back; a moved revision is `stale-revision`.
    async fn put(&self, id: &PictureId, object: StoredObject, expect: u64) -> Done<StoredPicture> {
        match self.write(object, Some(expect)).await? {
            Outcome::Done(_) => self.stored(&self.read(id).await?),
            Outcome::Conflict { .. } => no(PictureCode::StaleRevision),
            Outcome::Gone => no(PictureCode::UnknownObject),
            _ => Err(Stop::Unavailable),
        }
    }

    /// The own object `id`, at the revision `expect` or `stale-revision`.
    async fn at(&self, id: &PictureId, expect: Revision) -> Done<StoredObject> {
        let object = self.read(id).await?;
        if object.rev == expect.0 {
            Ok(object)
        } else {
            no(PictureCode::StaleRevision)
        }
    }

    async fn all_own(&self) -> Done<Vec<StoredObject>> {
        let query = Query::new()
            .in_context(CONTEXT)
            .ordered(Order::PublishedAsc);
        let rows = self.store.query(&query).await.map_err(|e| stop_of(&e))?;
        Ok(rows.into_iter().filter(|o| self.owned(o)).collect())
    }

    /// The object with the content of `picture` and `image` in place of the old one.
    fn rewritten(
        mut object: StoredObject,
        picture: &Picture,
        image: Option<&ImageRecord>,
    ) -> StoredObject {
        picture
            .name()
            .as_str()
            .clone_into(&mut object.envelope.name);
        object.envelope.object_type = picture.kind().name().to_string();
        object.content = to_value(picture, image);
        object
    }

    async fn create_one(&self, picture: Picture) -> Done<StoredPicture> {
        // A new work has no image: an image comes only through `attach_image`, from a stored file.
        if picture.image().is_some() {
            return no(PictureCode::BadRecord);
        }
        self.kinds
            .kind(&picture.kind().name())
            .map_err(|r| Stop::No(r.picture_code()))?;
        let mut envelope =
            Envelope::new(picture.kind().name().to_string(), picture.name().as_str());
        envelope.context = Some(CONTEXT.to_owned());
        let object = StoredObject::new(envelope, MEDIA_TYPE, to_value(&picture, None));
        let id = PictureId::parse(&object.envelope.id.to_string())
            .map_err(|_| Stop::No(PictureCode::BadRecord))?;
        match self.write(object, None).await? {
            Outcome::Done(_) => self.stored(&self.read(&id).await?),
            _ => Err(Stop::Unavailable),
        }
    }

    async fn list_page(&self, after: Option<PageCursor>, take: usize) -> Done<Page<StoredPicture>> {
        let own = self.all_own().await?;
        // The cursor is the position the next page starts at; text that is no position starts at the beginning.
        let from = after
            .and_then(|cursor| cursor.0.parse::<usize>().ok())
            .unwrap_or(0);
        let items = own
            .iter()
            .skip(from)
            .take(take)
            .map(|object| self.stored(object))
            .collect::<Done<Vec<_>>>()?;
        let end = from.saturating_add(items.len());
        let next = (end < own.len()).then(|| PageCursor(end.to_string()));
        Ok(Page { items, next })
    }

    async fn attach_one(
        &self,
        id: &PictureId,
        expect: Revision,
        image: ImageName,
        content: FileRef,
    ) -> Done<StoredPicture> {
        let object = self.at(id, expect).await?;
        let (mut picture, _) = from_value(&object.envelope.name, &object.content, &self.kinds)
            .map_err(|r| Stop::No(r.picture_code()))?;
        // A missing file and the file of someone else answer alike, before anything is said about its content.
        let entry = self
            .files
            .stat_by_ref(&content)
            .await
            .map_err(|_| Stop::No(PictureCode::UnknownObject))?;
        let record = refused(ImageRecord::from_entry(image.clone(), &entry))?;
        refused(picture.attach(image))?;
        self.put(
            id,
            Self::rewritten(object, &picture, Some(&record)),
            expect.0,
        )
        .await
    }

    async fn detach_one(&self, id: &PictureId, expect: Revision) -> Done<StoredPicture> {
        let object = self.at(id, expect).await?;
        let (mut picture, _) = from_value(&object.envelope.name, &object.content, &self.kinds)
            .map_err(|r| Stop::No(r.picture_code()))?;
        if picture.detach().is_none() {
            return self.stored(&object);
        }
        self.put(id, Self::rewritten(object, &picture, None), expect.0)
            .await
    }

    async fn replace_one(
        &self,
        id: &PictureId,
        expect: Revision,
        picture: Picture,
    ) -> Done<StoredPicture> {
        let object = self.at(id, expect).await?;
        let (old, image) = from_value(&object.envelope.name, &object.content, &self.kinds)
            .map_err(|r| Stop::No(r.picture_code()))?;
        let kind = self
            .kinds
            .shared(&picture.kind().name())
            .map_err(|r| Stop::No(r.picture_code()))?;
        // The title, kind and license come from the caller; the image stays the stored one.
        let kept = Picture::kept(
            kind,
            picture.name().clone(),
            picture.license_handle(),
            old.image().cloned(),
        );
        self.put(id, Self::rewritten(object, &kept, image.as_ref()), expect.0)
            .await
    }
}

#[async_trait]
impl<S: Store> Pictures for ObjectPictures<S> {
    async fn create(&self, picture: Picture) -> Verdict<StoredPicture> {
        verdict(self.create_one(picture).await)
    }

    async fn get(&self, id: &PictureId) -> Verdict<StoredPicture> {
        verdict(async { self.stored(&self.read(id).await?) }.await)
    }

    async fn list(&self, after: Option<PageCursor>, take: usize) -> Verdict<Page<StoredPicture>> {
        verdict(self.list_page(after, take).await)
    }

    async fn attach_image(
        &self,
        id: &PictureId,
        expect: Revision,
        image: ImageName,
        content: FileRef,
    ) -> Verdict<StoredPicture> {
        verdict(self.attach_one(id, expect, image, content).await)
    }

    async fn detach_image(&self, id: &PictureId, expect: Revision) -> Verdict<StoredPicture> {
        verdict(self.detach_one(id, expect).await)
    }

    async fn replace(
        &self,
        id: &PictureId,
        expect: Revision,
        picture: Picture,
    ) -> Verdict<StoredPicture> {
        verdict(self.replace_one(id, expect, picture).await)
    }
}
