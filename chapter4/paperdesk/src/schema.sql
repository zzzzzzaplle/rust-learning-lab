PRAGMA foreign_keys = ON;
CREATE TABLE IF NOT EXISTS papers (
    id INTEGER PRIMARY KEY,
    path TEXT NOT NULL UNIQUE,
    title TEXT NOT NULL CHECK (length(trim(title)) > 0),
    author TEXT NOT NULL,
    year TEXT NOT NULL,
    status TEXT NOT NULL CHECK (status IN ('未读','在读','已读')),
    last_read TEXT NOT NULL
);
CREATE TABLE IF NOT EXISTS tags (
    paper_id INTEGER NOT NULL REFERENCES papers(id) ON DELETE CASCADE,
    name TEXT NOT NULL,
    PRIMARY KEY (paper_id,name)
);
CREATE TABLE IF NOT EXISTS notes (
    paper_id INTEGER NOT NULL REFERENCES papers(id) ON DELETE CASCADE,
    position INTEGER NOT NULL,
    page INTEGER NOT NULL CHECK (page > 0),
    quote TEXT NOT NULL,
    comment TEXT NOT NULL,
    PRIMARY KEY (paper_id,position)
);
