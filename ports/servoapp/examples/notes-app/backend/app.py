"""
ServoNotes - Notes App with Native Integration APIs

Demonstrates ServoApp's ability to provide native desktop features
through backend APIs that bridge web UI to system capabilities.

Native APIs provided:
- File dialogs (open/save)
- Clipboard (read/write)
- System notifications
"""

import json
import os
import subprocess
import tempfile
from datetime import datetime
from flask import Flask, request, jsonify, render_template_string

app = Flask(__name__)

# In-memory storage for demo (would use SQLite in production)
notes = {}
note_counter = 0


# =============================================================================
# Native API Endpoints
# =============================================================================

@app.route('/api/native/file-dialog/open', methods=['POST'])
def native_file_open():
    """
    Open a native file dialog to select a file.
    Uses zenity on Linux, osascript on macOS.
    """
    try:
        # Try zenity first (Linux)
        result = subprocess.run(
            ['zenity', '--file-selection', '--title=Open Note'],
            capture_output=True,
            text=True,
            timeout=60
        )

        if result.returncode == 0:
            filepath = result.stdout.strip()
            if filepath and os.path.exists(filepath):
                with open(filepath, 'r') as f:
                    content = f.read()
                return jsonify({
                    'success': True,
                    'filepath': filepath,
                    'content': content,
                    'filename': os.path.basename(filepath)
                })

        return jsonify({'success': False, 'error': 'No file selected'})

    except FileNotFoundError:
        # Try osascript for macOS
        try:
            script = '''
            tell application "System Events"
                activate
                set theFile to choose file with prompt "Open Note"
                return POSIX path of theFile
            end tell
            '''
            result = subprocess.run(
                ['osascript', '-e', script],
                capture_output=True,
                text=True,
                timeout=60
            )

            if result.returncode == 0:
                filepath = result.stdout.strip()
                if filepath and os.path.exists(filepath):
                    with open(filepath, 'r') as f:
                        content = f.read()
                    return jsonify({
                        'success': True,
                        'filepath': filepath,
                        'content': content,
                        'filename': os.path.basename(filepath)
                    })

            return jsonify({'success': False, 'error': 'No file selected'})

        except Exception as e:
            return jsonify({'success': False, 'error': str(e)})

    except Exception as e:
        return jsonify({'success': False, 'error': str(e)})


@app.route('/api/native/file-dialog/save', methods=['POST'])
def native_file_save():
    """
    Open a native file dialog to save a file.
    """
    data = request.json or {}
    content = data.get('content', '')
    suggested_name = data.get('filename', 'untitled.txt')

    try:
        # Try zenity first (Linux)
        result = subprocess.run(
            ['zenity', '--file-selection', '--save',
             '--title=Save Note',
             '--filename=' + suggested_name,
             '--confirm-overwrite'],
            capture_output=True,
            text=True,
            timeout=60
        )

        if result.returncode == 0:
            filepath = result.stdout.strip()
            if filepath:
                with open(filepath, 'w') as f:
                    f.write(content)
                return jsonify({
                    'success': True,
                    'filepath': filepath,
                    'filename': os.path.basename(filepath)
                })

        return jsonify({'success': False, 'error': 'Save cancelled'})

    except FileNotFoundError:
        # Try osascript for macOS
        try:
            script = f'''
            tell application "System Events"
                activate
                set theFile to choose file name with prompt "Save Note" default name "{suggested_name}"
                return POSIX path of theFile
            end tell
            '''
            result = subprocess.run(
                ['osascript', '-e', script],
                capture_output=True,
                text=True,
                timeout=60
            )

            if result.returncode == 0:
                filepath = result.stdout.strip()
                if filepath:
                    with open(filepath, 'w') as f:
                        f.write(content)
                    return jsonify({
                        'success': True,
                        'filepath': filepath,
                        'filename': os.path.basename(filepath)
                    })

            return jsonify({'success': False, 'error': 'Save cancelled'})

        except Exception as e:
            return jsonify({'success': False, 'error': str(e)})

    except Exception as e:
        return jsonify({'success': False, 'error': str(e)})


@app.route('/api/native/clipboard/read', methods=['GET'])
def native_clipboard_read():
    """
    Read text from system clipboard.
    """
    try:
        # Try xclip first (Linux)
        result = subprocess.run(
            ['xclip', '-selection', 'clipboard', '-o'],
            capture_output=True,
            text=True,
            timeout=5
        )

        if result.returncode == 0:
            return jsonify({
                'success': True,
                'content': result.stdout
            })

    except FileNotFoundError:
        pass

    try:
        # Try pbpaste (macOS)
        result = subprocess.run(
            ['pbpaste'],
            capture_output=True,
            text=True,
            timeout=5
        )

        if result.returncode == 0:
            return jsonify({
                'success': True,
                'content': result.stdout
            })

    except FileNotFoundError:
        pass

    return jsonify({
        'success': False,
        'error': 'Clipboard not available (install xclip on Linux)'
    })


@app.route('/api/native/clipboard/write', methods=['POST'])
def native_clipboard_write():
    """
    Write text to system clipboard.
    """
    data = request.json or {}
    content = data.get('content', '')

    try:
        # Try xclip first (Linux)
        process = subprocess.Popen(
            ['xclip', '-selection', 'clipboard'],
            stdin=subprocess.PIPE,
            text=True
        )
        process.communicate(input=content, timeout=5)

        if process.returncode == 0:
            return jsonify({'success': True})

    except FileNotFoundError:
        pass

    try:
        # Try pbcopy (macOS)
        process = subprocess.Popen(
            ['pbcopy'],
            stdin=subprocess.PIPE,
            text=True
        )
        process.communicate(input=content, timeout=5)

        if process.returncode == 0:
            return jsonify({'success': True})

    except FileNotFoundError:
        pass

    return jsonify({
        'success': False,
        'error': 'Clipboard not available (install xclip on Linux)'
    })


@app.route('/api/native/notification', methods=['POST'])
def native_notification():
    """
    Show a system notification.
    """
    data = request.json or {}
    title = data.get('title', 'ServoNotes')
    message = data.get('message', '')

    try:
        # Try notify-send (Linux)
        result = subprocess.run(
            ['notify-send', title, message],
            capture_output=True,
            timeout=5
        )

        if result.returncode == 0:
            return jsonify({'success': True})

    except FileNotFoundError:
        pass

    try:
        # Try osascript (macOS)
        script = f'display notification "{message}" with title "{title}"'
        result = subprocess.run(
            ['osascript', '-e', script],
            capture_output=True,
            timeout=5
        )

        if result.returncode == 0:
            return jsonify({'success': True})

    except FileNotFoundError:
        pass

    return jsonify({
        'success': False,
        'error': 'Notifications not available (install libnotify on Linux)'
    })


# =============================================================================
# Notes CRUD API
# =============================================================================

@app.route('/api/notes', methods=['GET'])
def get_notes():
    """Get all notes."""
    return jsonify(list(notes.values()))


@app.route('/api/notes', methods=['POST'])
def create_note():
    """Create a new note."""
    global note_counter

    data = request.json or {}
    note_counter += 1

    note = {
        'id': note_counter,
        'title': data.get('title', 'Untitled'),
        'content': data.get('content', ''),
        'created': datetime.now().isoformat(),
        'modified': datetime.now().isoformat()
    }

    notes[note_counter] = note
    return jsonify(note), 201


@app.route('/api/notes/<int:note_id>', methods=['PUT'])
def update_note(note_id):
    """Update a note."""
    if note_id not in notes:
        return jsonify({'error': 'Note not found'}), 404

    data = request.json or {}
    note = notes[note_id]

    if 'title' in data:
        note['title'] = data['title']
    if 'content' in data:
        note['content'] = data['content']

    note['modified'] = datetime.now().isoformat()

    return jsonify(note)


@app.route('/api/notes/<int:note_id>', methods=['DELETE'])
def delete_note(note_id):
    """Delete a note."""
    if note_id not in notes:
        return jsonify({'error': 'Note not found'}), 404

    del notes[note_id]
    return '', 204


@app.route('/health')
def health():
    """Health check endpoint."""
    return jsonify({'status': 'ok'})


# =============================================================================
# Main UI
# =============================================================================

@app.route('/')
def index():
    """Main notes application UI."""
    return render_template_string(HTML_TEMPLATE)


HTML_TEMPLATE = '''
<!DOCTYPE html>
<html lang="en">
<head>
    <meta charset="UTF-8">
    <meta name="viewport" content="width=device-width, initial-scale=1.0">
    <title>ServoNotes</title>
    <style>
        * {
            box-sizing: border-box;
            margin: 0;
            padding: 0;
        }

        body {
            font-family: -apple-system, BlinkMacSystemFont, 'Segoe UI', Roboto, sans-serif;
            background: #f5f5f5;
            height: 100vh;
            display: flex;
            flex-direction: column;
        }

        .toolbar {
            background: linear-gradient(135deg, #2c3e50 0%, #3498db 100%);
            padding: 12px 20px;
            display: flex;
            gap: 10px;
            align-items: center;
            box-shadow: 0 2px 10px rgba(0,0,0,0.2);
        }

        .toolbar h1 {
            color: white;
            font-size: 1.3em;
            margin-right: auto;
        }

        .toolbar button {
            background: rgba(255,255,255,0.2);
            color: white;
            border: 1px solid rgba(255,255,255,0.3);
            padding: 8px 16px;
            border-radius: 6px;
            cursor: pointer;
            font-size: 0.9em;
            transition: all 0.2s;
        }

        .toolbar button:hover {
            background: rgba(255,255,255,0.3);
        }

        .main {
            display: flex;
            flex: 1;
            overflow: hidden;
        }

        .sidebar {
            width: 250px;
            background: white;
            border-right: 1px solid #ddd;
            overflow-y: auto;
        }

        .note-list {
            list-style: none;
        }

        .note-item {
            padding: 12px 16px;
            border-bottom: 1px solid #eee;
            cursor: pointer;
            transition: background 0.2s;
        }

        .note-item:hover {
            background: #f0f0f0;
        }

        .note-item.active {
            background: #e3f2fd;
            border-left: 3px solid #2196f3;
        }

        .note-item h3 {
            font-size: 0.95em;
            color: #333;
            margin-bottom: 4px;
        }

        .note-item p {
            font-size: 0.8em;
            color: #999;
        }

        .editor {
            flex: 1;
            display: flex;
            flex-direction: column;
            padding: 20px;
        }

        .editor-header {
            margin-bottom: 15px;
        }

        .editor-header input {
            width: 100%;
            font-size: 1.5em;
            padding: 8px;
            border: none;
            border-bottom: 2px solid #eee;
            outline: none;
        }

        .editor-header input:focus {
            border-bottom-color: #2196f3;
        }

        .editor-content {
            flex: 1;
        }

        .editor-content textarea {
            width: 100%;
            height: 100%;
            padding: 12px;
            border: 1px solid #ddd;
            border-radius: 8px;
            resize: none;
            font-family: inherit;
            font-size: 1em;
            line-height: 1.6;
            outline: none;
        }

        .editor-content textarea:focus {
            border-color: #2196f3;
        }

        .empty-state {
            flex: 1;
            display: flex;
            align-items: center;
            justify-content: center;
            color: #999;
            font-size: 1.1em;
        }

        .status-bar {
            background: #2c3e50;
            color: rgba(255,255,255,0.7);
            padding: 6px 16px;
            font-size: 0.8em;
            display: flex;
            justify-content: space-between;
        }

        .native-api-badge {
            background: rgba(46, 204, 113, 0.3);
            padding: 2px 8px;
            border-radius: 4px;
            color: #2ecc71;
        }
    </style>
</head>
<body>
    <div class="toolbar">
        <h1>ServoNotes</h1>
        <button onclick="newNote()">New</button>
        <button onclick="openFile()">Open</button>
        <button onclick="saveFile()">Save</button>
        <button onclick="copyToClipboard()">Copy</button>
        <button onclick="pasteFromClipboard()">Paste</button>
    </div>

    <div class="main">
        <div class="sidebar">
            <ul class="note-list" id="noteList">
                <!-- Notes will be inserted here -->
            </ul>
        </div>

        <div class="editor" id="editor">
            <div class="empty-state">
                Select a note or create a new one
            </div>
        </div>
    </div>

    <div class="status-bar">
        <span id="status">Ready</span>
        <span class="native-api-badge">Native APIs Enabled</span>
    </div>

    <script>
        let currentNote = null;
        let notes = [];

        // Load notes on startup
        loadNotes();

        async function loadNotes() {
            const response = await fetch('/api/notes');
            notes = await response.json();
            renderNoteList();
        }

        function renderNoteList() {
            const list = document.getElementById('noteList');
            list.innerHTML = notes.map(note => `
                <li class="note-item ${currentNote?.id === note.id ? 'active' : ''}"
                    onclick="selectNote(${note.id})">
                    <h3>${escapeHtml(note.title)}</h3>
                    <p>${new Date(note.modified).toLocaleDateString()}</p>
                </li>
            `).join('');
        }

        function selectNote(id) {
            currentNote = notes.find(n => n.id === id);
            renderEditor();
            renderNoteList();
        }

        function renderEditor() {
            const editor = document.getElementById('editor');

            if (!currentNote) {
                editor.innerHTML = '<div class="empty-state">Select a note or create a new one</div>';
                return;
            }

            editor.innerHTML = `
                <div class="editor-header">
                    <input type="text" id="noteTitle" value="${escapeHtml(currentNote.title)}"
                           onchange="updateNote()" placeholder="Note title">
                </div>
                <div class="editor-content">
                    <textarea id="noteContent" onchange="updateNote()"
                              placeholder="Start typing...">${escapeHtml(currentNote.content)}</textarea>
                </div>
            `;
        }

        async function newNote() {
            const response = await fetch('/api/notes', {
                method: 'POST',
                headers: { 'Content-Type': 'application/json' },
                body: JSON.stringify({ title: 'New Note', content: '' })
            });

            const note = await response.json();
            notes.unshift(note);
            currentNote = note;
            renderNoteList();
            renderEditor();

            // Focus title
            setTimeout(() => {
                document.getElementById('noteTitle')?.select();
            }, 100);

            setStatus('Created new note');
        }

        async function updateNote() {
            if (!currentNote) return;

            const title = document.getElementById('noteTitle').value;
            const content = document.getElementById('noteContent').value;

            const response = await fetch(`/api/notes/${currentNote.id}`, {
                method: 'PUT',
                headers: { 'Content-Type': 'application/json' },
                body: JSON.stringify({ title, content })
            });

            const updated = await response.json();
            const index = notes.findIndex(n => n.id === currentNote.id);
            if (index >= 0) {
                notes[index] = updated;
                currentNote = updated;
            }

            renderNoteList();
            setStatus('Note saved');
        }

        // Native API functions
        async function openFile() {
            setStatus('Opening file dialog...');

            const response = await fetch('/api/native/file-dialog/open', {
                method: 'POST'
            });

            const result = await response.json();

            if (result.success) {
                // Create new note with file content
                const noteResponse = await fetch('/api/notes', {
                    method: 'POST',
                    headers: { 'Content-Type': 'application/json' },
                    body: JSON.stringify({
                        title: result.filename,
                        content: result.content
                    })
                });

                const note = await noteResponse.json();
                notes.unshift(note);
                currentNote = note;
                renderNoteList();
                renderEditor();

                setStatus(`Opened: ${result.filename}`);

                // Show notification
                await fetch('/api/native/notification', {
                    method: 'POST',
                    headers: { 'Content-Type': 'application/json' },
                    body: JSON.stringify({
                        title: 'File Opened',
                        message: `Loaded ${result.filename}`
                    })
                });
            } else {
                setStatus(result.error || 'Open cancelled');
            }
        }

        async function saveFile() {
            if (!currentNote) {
                setStatus('No note selected');
                return;
            }

            setStatus('Opening save dialog...');

            const response = await fetch('/api/native/file-dialog/save', {
                method: 'POST',
                headers: { 'Content-Type': 'application/json' },
                body: JSON.stringify({
                    content: currentNote.content,
                    filename: currentNote.title + '.txt'
                })
            });

            const result = await response.json();

            if (result.success) {
                setStatus(`Saved: ${result.filename}`);

                // Show notification
                await fetch('/api/native/notification', {
                    method: 'POST',
                    headers: { 'Content-Type': 'application/json' },
                    body: JSON.stringify({
                        title: 'File Saved',
                        message: `Saved to ${result.filepath}`
                    })
                });
            } else {
                setStatus(result.error || 'Save cancelled');
            }
        }

        async function copyToClipboard() {
            if (!currentNote) {
                setStatus('No note selected');
                return;
            }

            const response = await fetch('/api/native/clipboard/write', {
                method: 'POST',
                headers: { 'Content-Type': 'application/json' },
                body: JSON.stringify({ content: currentNote.content })
            });

            const result = await response.json();

            if (result.success) {
                setStatus('Copied to clipboard');
            } else {
                setStatus(result.error || 'Copy failed');
            }
        }

        async function pasteFromClipboard() {
            const response = await fetch('/api/native/clipboard/read');
            const result = await response.json();

            if (result.success && currentNote) {
                const textarea = document.getElementById('noteContent');
                if (textarea) {
                    // Insert at cursor or append
                    const start = textarea.selectionStart;
                    const end = textarea.selectionEnd;
                    const text = textarea.value;

                    textarea.value = text.substring(0, start) + result.content + text.substring(end);
                    textarea.selectionStart = textarea.selectionEnd = start + result.content.length;

                    updateNote();
                    setStatus('Pasted from clipboard');
                }
            } else if (!currentNote) {
                setStatus('No note selected');
            } else {
                setStatus(result.error || 'Paste failed');
            }
        }

        function setStatus(message) {
            document.getElementById('status').textContent = message;
        }

        function escapeHtml(text) {
            const div = document.createElement('div');
            div.textContent = text;
            return div.innerHTML;
        }
    </script>
</body>
</html>
'''


if __name__ == '__main__':
    app.run(debug=True)
