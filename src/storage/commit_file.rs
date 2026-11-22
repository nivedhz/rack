use std::{fs, path::Path};

use crate::{
    domain::{
        commit::{CommitEntry, CommitId},
        repository::Repository,
    },
    error::{Error, Result},
    storage::fsutil,
};

pub fn get_entry(repo: &Repository, commit: &CommitId) -> Result<CommitEntry> {
    if !repo.commit_entry_file(commit).exists() {
        return Err(Error::CommitNotFound {
            commit: commit.hash(),
        });
    }
    let commit_content =
        fsutil::read_file_to_string(&repo.commit_entry_file(commit)).unwrap_or_default();

    CommitEntry::from_string(commit_content, commit.hash())
}

pub fn write_commit(
    repo: &Repository,
    commit: &CommitEntry,
    id: &CommitId,
    head_file: &Path,
) -> Result<()> {
    if !repo.commit_entry_dir(id).exists() {
        fs::create_dir(repo.commit_entry_dir(id))?;
    }
    if !repo.commit_entry_file(id).exists() {
        fsutil::write_atomic(&repo.commit_entry_file(id), &commit.serialize())?;
    }

    fsutil::write_atomic(head_file, id.hash().as_bytes())?;

    Ok(())
}
