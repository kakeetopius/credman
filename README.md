# cman

cman is a local command-line credential manager for login credentials and keys.

## Features

- **Secure local storage**: Locally stores encrypted credentials.
- **Multiple secret types**: Support for login credentials and keys
- **Password generation**: Auto-generate secure passwords or provide your own
- **JSON output**: Export secrets in JSON format for scripting

## Installation

### Build from source

Requires Rust 1.70+ and development headers for OpenSSL.

```bash
git clone https://github.com/kakeetopius/credman.git
cd credman

cargo install --path .
```

## Quick start

```sh
cman init

cman login add --name github --user myusername
cman login get github --field pass

cman key add --name youtube --description "youtube api key"
cman key get youtube --field key
```

## Database location

cman looks for its database in this order:

1. Explicitly passed via cli flag `--db-file`
2. Environment variable `$CMAN_DBFILE`
3. Default Location `$HOME/.creds.db`

## Login credentials

```sh
# Add a login; cman generates a password by default
cman login add --name github --user myusername

# Add a login with an explicit password
cman login add --name github --user myusername --password 'secret'

# Add a login and prompt for its password
cman login add --name github --user myusername --no-auto

# Get a field
cman login get github --field pass
cman login get github --field user
cman login get github --field name

# Get multiple entries
cman login get --multiple

# Change a field
cman login change github --field pass
cman login change github --field user --value newusername

# List and delete
cman login ls
cman login delete github
```

## Keys

```sh
# Add a key
cman key add --name openapi --description "Production key"

# Add a key with a value
cman key add --name openapi --key 'sk_live_blah'

# Get a field
cman key get openapi --field key
cman key get openapi --field desc
cman key get openapi --field user

# Change a field
cman key change openapi --field desc --value "New description"

# List and delete
cman key ls
cman key delete openapi
```

## Import and export

Import entries from a CSV file:

```sh
cman import --file secrets.csv
```

The format below is used for importing credentials. Use `?` as the password placeholder to generate a password:

```csv
login,name,username,password
key,name,username,description,key_value
```

Note that the first field should either be 'login' or 'key'.

Export entries:

```sh
cman export
cman export --format json --pretty
cman export --format list --output secrets.csv
```

## Other commands

```sh
# List every stored entry
cman ls

# Change the master password
cman admin change-master

# Generate shell completions
cman completions bash
```

## Help

```sh
cman --help
cman login --help
cman login add --help
cman key get --help
```

## Security

- Credentials are encrypted using SQLCipher with AES-256
- Master password protects access to the database
- No secrets are logged or written to temporary files
- All operations are performed in-memory.

## License

[MIT](./LICENSE)
