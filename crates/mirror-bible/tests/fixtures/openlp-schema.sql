-- OpenLP's Bible layout, as in its sqlite files.
CREATE TABLE metadata ("key" VARCHAR(255) NOT NULL, value VARCHAR(255), PRIMARY KEY ("key"));
CREATE TABLE book (id INTEGER NOT NULL, book_reference_id INTEGER, testament_reference_id INTEGER, name VARCHAR(50), PRIMARY KEY (id));
CREATE TABLE verse (id INTEGER NOT NULL, book_id INTEGER, chapter INTEGER, verse INTEGER, text TEXT, PRIMARY KEY (id), FOREIGN KEY(book_id) REFERENCES book (id));
