# Day XX - [Puzzle Name]

## Usage

1. Copy this template folder:
   ```bash
   cp -r template dayXX
   ```

2. Update `Cargo.toml` with the correct day number

3. Add the new day to the workspace members in the root `Cargo.toml`:
   ```toml
   members = [
       "day01",
       "dayXX",
   ]
   ```

4. Paste your puzzle input into `/inputs/dayXX.txt` (create `/inputs/` if needed)

5. Implement solutions in `src/main.rs`

6. Run with:
   ```bash
   cargo run --bin dayXX
   ```

7. Test with:
   ```bash
   cargo test --bin dayXX
   ```

## Notes

- Part 1 and Part 2 are separate functions for clarity
- Tests use the example input from the puzzle description
- Input is read from `/inputs/dayXX.txt` based on the package name
