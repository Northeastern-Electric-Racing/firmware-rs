# can-flash-cli

Command-line tool for flashing application firmware onto an ECU over CAN.

The CLI uploads the application ELF to the CAN flashing server, which transfers it
over CAN to the ECU's custom bootloader and reports firmware update progress.

## Setup

1. Build the CLI from this directory:

   ```sh
   cargo build --release
   ```

2. Add an alias to `~/.bashrc` (Bash) or `~/.zshrc` (Zsh) that sources the
   environment script:

   ```sh
   alias canenv='source <path-to-firmware-rs>/utilities/can-flash-cli/can-flash-env.sh'
   ```

   Run `canenv` in a new shell before using `can` commands.

## Usage

Before flashing, make sure [Ajax](https://github.com/Northeastern-Electric-Racing/Ajax)
is running in server mode on the TPU.

Run `can flash` from the project directory with the CAN flashing server's URL,
including scheme and port. It builds the release binary first, then flashes it:

```sh
can flash --host http://<server>:<port>
```

The CLI reads the ECU name from the project's `Cargo.toml`:

```toml
[package.metadata.can-flash]
ecu = "<ecu>"
```

The name must match an ECU in Odyssey-Definitions’ `can-bootloader/ecus.json`.

From a workspace root, select the project with `-p`:

```sh
can flash --host <url> -p <package>
```

Pass features the same way as to `cargo build`:

```sh
can flash --host <url> --features <feature>
```

To flash an ELF outside a Cargo project, pass both the file and the ECU:

```sh
can flash --host <url> --elf path/to/firmware --ecu <ecu>
```

Run `can flash --help` for all options.

## Notes

- Debug information and symbols are removed from the ELF before upload. The file on
  disk is not changed.
- By default, `can flash` has Ajax send a CAN boot-entry request to the
  running application, which must handle it with `boot-control`. Use
  `--already-in-bootloader` to skip this if the ECU has no valid application or is
  already in update mode.
- Ajax handles one flash at a time and rejects uploads while busy.
- The CLI does not retry uploads. If the connection drops, Ajax stops the
  flash before its next CAN operation. If a retry reports that Ajax is busy, wait
  a few seconds and try again. If the ECU stayed in update mode, use
  `--already-in-bootloader`.
