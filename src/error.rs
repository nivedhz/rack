#[derive(thiserror::Error, Debug)]
pub enum Error {
    #[error("fatal: {path} has no parent")]
    NoParent { path: String },
    #[error("fatal: cannot perform changes as '{path}' and '{path}' are the same!")]
    PathIsSame { path: String },
    #[error("fatal: '{path}' is not inside repository '{repo}'")]
    PathNotInRepo { path: String, repo: String },
    #[error("fatal: not a rack repository (or any parent up to mount point /)")]
    NotInRackRepo,
    #[error("fatal: path '{path}' is not under version control!")]
    PathNotVersionControlled { path: String },
    #[error("fatal: path '{path}' did not match any path")]
    PathNotFound { path: String },
    #[error("fatal: path '{path}' is a dir and hence didn't match any files")]
    PathIsDir { path: String },
    #[error("fatal: {message}\nvalid keys: user.name, user.email")]
    InvalidConfig { message: String },
    #[error("fatal: config not found\n{message}")]
    ConfigNotFound { message: String },
    #[error("fatal: no changes added to commit! ({message})")]
    NoFileAdded { message: String },
    #[error("fatal: no commits found! ({message})")]
    NoCommitsFound { message: String },
    #[error("fatal: commit '{commit}' did not match any commits.")]
    CommitNotFound { commit: String },
    #[error("fatal: '{hash}' is an invalid commit id")]
    InvalidCommit { hash: String },
    #[error("fatal: {message}")]
    InvalidObject { message: String },
    #[error("fatal: {name} is an invalid branch name!")]
    InvalidBranch { name: String },
    #[error("fatal: a branch named '{name}' already exists!")]
    BranchExists { name: String },
    #[error("fatal: branch named '{name}' doesn't exist!")]
    BranchNotExists { name: String },
    #[error("fatal: branch '{name}' is currently in use!")]
    BranchInUse { name: String },
    #[error("fatal: no path provided")]
    NoPathProvided,
    #[error("fatal: tag '{tag}' not found")]
    TagNotFound { tag: String },
    #[error("fatal: tag '{tag}' already exists")]
    TagAlreadyExists { tag: String },
    #[error("fatal: tag '{tag}' is an invalid name")]
    InvalidTag { tag: String },
    #[error("fatal: could not resolve the ref 'HEAD'")]
    HeadNotResolved,
    #[error(transparent)]
    Convert(#[from] std::convert::Infallible),
    #[error(transparent)]
    TomlDeserialize(#[from] toml::de::Error),
    #[error(transparent)]
    TomlSerialize(#[from] toml::ser::Error),
    #[error(transparent)]
    Io(#[from] std::io::Error),
    #[error(transparent)]
    ParseInt(#[from] std::num::ParseIntError),
    #[error(transparent)]
    Utf8(#[from] std::string::FromUtf8Error),
    #[error(transparent)]
    StripPrefix(#[from] std::path::StripPrefixError),
    #[error(transparent)]
    Persist(#[from] tempfile::PersistError),
}

pub type Result<T> = std::result::Result<T, Error>;
