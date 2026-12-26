#!/bin/bash
# Run script for Hello Flask backend
# This is called by ServoApp to start the backend server

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
cd "$SCRIPT_DIR"

source .venv/bin/activate
cd backend
exec gunicorn --bind unix:/tmp/hello-flask.sock --workers 1 app:app
