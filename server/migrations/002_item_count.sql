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