# PDrive Backend

### Notes:

- Migrations folder is like git for database schema, use it to track how your db changes
- Read up on DB indexes (could be useful for foldering?)

### TODO:

- List subfolders
  - Query to find all folders with parent as x
- Create logging crate, one worker to handle all of the logs, write to another SQLite db?
  - Use this layer to profile workload behaviors
- Create users databse to handle authentication?

### Architecture

- All files are saved in the `data/uploads` directory
  - This may get slow if we have tons upon tons of files
  - Could organize files by first few characters of the UUID filename
- Data is stored in `data/pdrive.db`
