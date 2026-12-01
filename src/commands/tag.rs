use std::{env, fs};

use crate::{
    domain::{commit::CommitId, repo_path::RepoPath, repository::Repository},
    error::{Error, Result},
    storage::{baby_file, fsutil, head_file},
};

pub fn run(delete: bool, name: Option<String>) -> Result<()> {
    let repo = Repository::discover(&env::current_dir()?)?;
    let baby = baby_file::get_baby(&repo);

    if let Some(name) = name {
        let tag_ref = repo.tag_ref(&name);
        if delete {
            if !tag_ref.exists() {
                return Err(Error::TagNotFound { tag: name });
            }
            let tag_content = fsutil::read_file_to_string(&tag_ref)?;
            let tag_commit = CommitId::new(tag_content)?;

            fs::remove_file(&tag_ref)?;
            println!("deleted tag '{}' ({})", name, tag_commit.short());
            return Ok(());
        }

        let head_path = repo.head(&baby.path_name().path());
        if !head_path.exists() {
            return Err(Error::HeadNotResolved);
        }
        if tag_ref.exists() {
            return Err(Error::TagAlreadyExists { tag: name });
        }

        let curr_head = head_file::get_commit(&head_path)?;
        if name.contains('/') || name.contains('\\') {
            return Err(Error::InvalidTag { tag: name });
        }
        fsutil::write_atomic(&tag_ref, &curr_head.serialize())?;
        println!("created tag '{}' ({})", name, curr_head.short());
        return Ok(());
    }

    let ref_tags = fs::read_dir(repo.tag_ref_dir())?;
    for tag in ref_tags {
        let tag = RepoPath::new(tag?.path());
        print!("{}  ", tag.strip_prefix(&repo.tag_ref_dir())?)
    }
    if fs::read_dir(repo.tag_ref_dir())?.next().is_some() {
        println!();
    }

    Ok(())
}
