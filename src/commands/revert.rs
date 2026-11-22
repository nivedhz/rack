use std::env;

use crate::{
    domain::{
        commit::{CommitEntry, CommitId, CommitParent},
        repository::Repository,
    },
    error::Result,
    storage::{baby_file, commit_file, fsutil, head_file, ignore_file, repository},
};

pub fn run(commit: String) -> Result<()> {
    let repo = Repository::discover(&env::current_dir()?)?;
    let ig = ignore_file::get_ignored(&repo)?;
    let baby = baby_file::get_baby(&repo);

    let target_commit = CommitId::new(commit)?;
    let target_commit_entry = commit_file::get_entry(&repo, &target_commit)?;
    let target_commit_parent = target_commit_entry.parent();

    let head_file = repo.head(&baby.path_name().path());
    let curr_head_id = head_file::get_commit(&head_file)?;
    let curr_head = commit_file::get_entry(&repo, &curr_head_id)?;

    let new_msg = format!(
        "Revert \"{}\"\nThis reverts commit {}",
        target_commit_entry.message(),
        target_commit_entry.id().hash()
    );
    if let CommitParent::Parent(id) = target_commit_parent {
        let prev_commit = commit_file::get_entry(&repo, &id)?;
        let new_commit = CommitEntry::new(
            CommitId::random(),
            CommitParent::Parent(curr_head.id()),
            new_msg,
            prev_commit.author(),
            prev_commit.timestamp(),
            prev_commit.idx(),
        );
        commit_file::write_commit(&repo, &new_commit, &new_commit.id(), &head_file)?;
        fsutil::materialize_commit(&new_commit.id(), &repo, &ig)?;
    } else {
        let new_commit = CommitEntry::new(
            CommitId::random(),
            CommitParent::Parent(curr_head.id()),
            new_msg,
            target_commit_entry.author(),
            target_commit_entry.timestamp(),
            target_commit_entry.idx(),
        );
        commit_file::write_commit(&repo, &new_commit, &new_commit.id(), &head_file)?;
        repository::clear_root(&repo, &ig)?;
    }
    Ok(())
}
