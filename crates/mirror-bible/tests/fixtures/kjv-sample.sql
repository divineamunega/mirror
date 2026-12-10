-- A few verses, keeping the KJV's italics and Psalm-title markers.
INSERT INTO metadata VALUES ('name', 'KJV'), ('copyright', 'Public Domain');
INSERT INTO book VALUES (1, 1, 1, 'Genesis'), (19, 19, 1, 'Psalms'), (43, 43, 2, 'John');
INSERT INTO verse VALUES
  (1, 1, 1, 1, 'In the beginning God created the heaven and the earth.'),
  (2, 1, 1, 2, 'And the earth was without form, and void; and darkness [was] upon the face of the deep.'),
  (3, 1, 2, 1, 'Thus the heavens and the earth were finished, and all the host of them.'),
  (4, 19, 23, 1, '<A Psalm of David.> The LORD [is] my shepherd; I shall not want.'),
  (5, 43, 3, 16, 'For God so loved the world, that he gave his only begotten Son, that whosoever believeth in him should not perish, but have everlasting life.'),
  (6, 43, 3, 17, 'For God sent not his Son into the world to condemn the world; but that the world through him might be saved.');
