-- Because workloads are (assumed to be) read heavy, we want to write
-- item counts on write, so that they aren't slow to retreive on read.

ALTER TABLE folders
ADD COLUMN item_count INTEGER NOT NULL DEFAULT 0
CHECK (item_count >= 0);

CREATE TRIGGER media_count_insert
AFTER INSERT ON media
BEGIN
    UPDATE folders
    SET item_count = item_count + 1
    WHERE id = NEW.folder_id;
END;

CREATE TRIGGER media_count_delete
AFTER DELETE ON media
BEGIN
    UPDATE folders
    SET item_count = item_count - 1
    WHERE id = OLD.folder_id;
END;

CREATE TRIGGER media_count_move
AFTER UPDATE OF folder_id ON media
WHEN OLD.folder_id IS NOT NEW.folder_id
BEGIN
    UPDATE folders
    SET item_count = item_count - 1
    WHERE id = OLD.folder_id;

    UPDATE folders
    SET item_count = item_count + 1
    WHERE id = NEW.folder_id;
END;

-- track subfolder count as well

ALTER TABLE folders
ADD COLUMN subfolder_count INTEGER NOT NULL DEFAULT 0
CHECK (subfolder_count >= 0);

CREATE TRIGGER folder_count_insert
AFTER INSERT ON folders
BEGIN
    UPDATE folders
    SET subfolder_count = subfolder_count + 1
    WHERE id = NEW.parent_id;
END;

CREATE TRIGGER folder_count_delete
AFTER DELETE ON folders
BEGIN
    UPDATE folders
    SET subfolder_count = subfolder_count - 1
    WHERE id = OLD.parent_id;
END;

CREATE TRIGGER folder_count_move
AFTER UPDATE OF parent_id ON folders
WHEN OLD.parent_id IS NOT NEW.parent_id
BEGIN
    UPDATE folders
    SET subfolder_count = subfolder_count - 1
    WHERE id = OLD.parent_id;

    UPDATE folders
    SET subfolder_count = subfolder_count + 1
    WHERE id = NEW.parent_id;
END;