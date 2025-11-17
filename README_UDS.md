# Servo Unix Domain Socket (UDS) Support

This fork of Servo implements the **Extended URL Specification** for accessing web applications over Unix domain sockets instead of TCP connections.

## Extended URL Specification

Servo supports an extended URL syntax that explicitly specifies the transport protocol:

```
scheme::transport//authority/path
```

### URL Formats

**Unix Domain Sockets:**
```bash
# Hostname mapping (uses /tmp/servo-sockets/localhost.sock)
http::unix//localhost/

# Explicit absolute socket path (note the three slashes)
http::unix///tmp/myapp.sock/

# Explicit relative socket path
http::unix//var/run/app.sock/
```

**TCP Connections (IETF Standard):**
```bash
# Standard TCP/HTTP connection (unchanged)
http://example.com/
https://www.example.com/
```

## Quick Start

### 1. Build Servo

Use the provided build script to ensure all dependencies are installed:

```bash
./build_and_setup.sh
```

### 2. Run the Demo

Use the all-in-one demo script:

```bash
# Interactive GUI mode
./run_uds_demo.sh

# Headless mode (screenshot)
./run_uds_demo.sh --headless
```

This script will:
- Set up the Python environment
- Start the Unix socket server
- Launch Servo browser
- Clean up on exit

### 3. Manual Usage

**Start the UDS server:**
```bash
cd examples
source ../venv/bin/activate
gunicorn --bind unix:/tmp/servo-sockets/localhost.sock unix_socket_server:app
```

**Launch Servo:**
```bash
./launch_servo.sh "http::unix//localhost/"
```

## Usage Examples

### Launch Servo with Different URLs

```bash
# Unix socket - hostname mapping
./launch_servo.sh "http::unix//localhost/"

# Unix socket - explicit path
./launch_servo.sh "http::unix///tmp/servo-sockets/localhost.sock/"

# TCP connection - falls back to IETF standard
./launch_servo.sh "https://www.example.com/"

# Headless mode
./launch_servo.sh --headless "http::unix//localhost/"
```

### Using the Address Bar

Once Servo is running, you can enter extended URL spec URLs directly in the address bar:

```
http::unix//localhost/test
http::unix//localhost/about
http::unix///tmp/app.sock/api/data
```

## Architecture

### Key Features

- **Pure URL-based routing**: Transport is specified in the URL itself
- **No configuration needed**: No environment variables or CLI flags
- **Clean fallback**: Standard URLs use TCP automatically
- **Socket path flexibility**: Support for both absolute and relative paths

### Implementation

- **Extended URL Parsing**: `components/net/transport_url.rs`
- **Unix Connector**: `components/net/unix_connector.rs`
- **HTTP Loading**: `components/net/http_loader.rs` (auto-detects transport)
- **Resource Management**: `components/net/resource_thread.rs`

### How It Works

1. URL is parsed by `TransportUrl` to detect transport type
2. For `unix` transport, socket path is extracted from authority component
3. HTTP loader automatically routes to Unix socket client
4. Standard URLs fall back to TCP client

## Scripts Reference

| Script | Purpose |
|--------|---------|
| `build_and_setup.sh` | **BUILD SCRIPT** - Set up environment and build Servo |
| `run_uds_demo.sh` | **RUN SCRIPT** - Start server and launch Servo demo |
| `launch_servo.sh` | Simple launcher for Servo with URL argument |
| `test_uds_integration.sh` | Integration test suite |
| `verify_uds_only.sh` | Verify UDS-only mode |
| `verify_no_tcp.sh` | Verify no TCP connections for UDS URLs |

## Testing

### Run Integration Tests

```bash
./test_uds_integration.sh
```

### Verify UDS-Only Mode

```bash
./verify_uds_only.sh
```

### Enable Debug Logging

```bash
RUST_LOG=net=debug ./launch_servo.sh "http::unix//localhost/"
```

## Example Server

A Flask + Gunicorn example server is provided in `examples/`:

**Install dependencies:**
```bash
python3 -m venv venv
source venv/bin/activate
pip install -r examples/requirements.txt
```

**Run server manually:**
```bash
cd examples
gunicorn --bind unix:/tmp/servo-sockets/localhost.sock unix_socket_server:app
```

The server provides helpful output including the correct URL to use:
```
✓ Server running on Unix socket
  Socket path: /tmp/servo-sockets/localhost.sock

  Test with Servo:
    ./launch_servo.sh "http::unix//localhost/"
```

## Troubleshooting

### Socket not found

```bash
# Verify socket exists
ls -la /tmp/servo-sockets/

# If missing, start the server
./run_uds_demo.sh
```

### Permission denied

```bash
# Check socket permissions
ls -l /tmp/servo-sockets/localhost.sock

# Fix permissions if needed
chmod 666 /tmp/servo-sockets/localhost.sock
```

### Connection refused

```bash
# Check if server is running
ps aux | grep gunicorn

# Check if socket is valid
test -S /tmp/servo-sockets/localhost.sock && echo "Socket exists"
```

### Build issues

```bash
# Use the build script which handles all dependencies
./build_and_setup.sh

# Or skip build to just setup environment
./build_and_setup.sh --skip-build
```

## URL Specification Details

### Hostname Mapping

When using `http::unix//localhost/`, Servo maps the hostname to a socket path:
- `localhost` → `/tmp/servo-sockets/localhost.sock`

### Explicit Paths

For explicit paths, use three slashes for absolute paths:
```
http::unix///tmp/myapp.sock/      # Absolute path
http::unix//var/run/app.sock/     # Relative path
```

### Path Extraction

The socket path is extracted from the URL authority component according to the extended URL specification. The actual HTTP path comes after the authority.

Example:
```
URL: http::unix///tmp/app.sock/api/users
     ├─ transport: unix
     ├─ socket: /tmp/app.sock
     └─ path: /api/users
```

## Security

### Socket Path Validation

Servo validates socket paths for security:
- Must be within allowed directories
- Checks for path traversal attacks
- Verifies socket file exists and is valid

### Network Isolation

Unix sockets provide network isolation benefits:
- No network stack involvement
- No TCP/IP overhead
- Local-only communication
- File system permissions control access

## Development

### Modified Components

- `components/net/transport_url.rs` - Extended URL specification parser
- `components/net/unix_connector.rs` - Unix socket connector
- `components/net/http_loader.rs` - Transport detection and routing
- `components/net/resource_thread.rs` - HTTP client initialization
- `components/net/connector.rs` - TCP client (for standard URLs)
- `ports/servoshell/parser.rs` - Address bar integration

### Adding New Transports

The extended URL specification is designed to be extensible. To add a new transport:

1. Add transport type to `Transport` enum in `transport_url.rs`
2. Implement parsing logic for the transport
3. Create a connector for the transport
4. Update HTTP loader to route to the connector

## References

- [Extended URL Specification](docs/extended-url-spec.md) *(if available)*
- [Servo Documentation](https://book.servo.org/)
- [Hyperlocal](https://github.com/softprops/hyperlocal) - Unix socket support for Hyper
