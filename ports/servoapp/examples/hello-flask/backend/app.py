"""
Hello Flask - ServoApp Demo

A minimal Flask application demonstrating ServoApp's
language-agnostic desktop application framework.
"""

from flask import Flask, render_template_string

app = Flask(__name__)

# Simple HTML template with modern styling
HTML_TEMPLATE = """
<!DOCTYPE html>
<html lang="en">
<head>
    <meta charset="UTF-8">
    <meta name="viewport" content="width=device-width, initial-scale=1.0">
    <title>Hello Flask</title>
    <style>
        * {
            box-sizing: border-box;
            margin: 0;
            padding: 0;
        }

        body {
            font-family: -apple-system, BlinkMacSystemFont, 'Segoe UI', Roboto, Oxygen, Ubuntu, sans-serif;
            background: linear-gradient(135deg, #667eea 0%, #764ba2 100%);
            min-height: 100vh;
            display: flex;
            align-items: center;
            justify-content: center;
            padding: 20px;
        }

        .container {
            background: white;
            border-radius: 16px;
            box-shadow: 0 20px 60px rgba(0, 0, 0, 0.3);
            padding: 40px;
            max-width: 500px;
            width: 100%;
            text-align: center;
        }

        h1 {
            color: #333;
            margin-bottom: 16px;
            font-size: 2.5em;
        }

        .subtitle {
            color: #666;
            margin-bottom: 24px;
            font-size: 1.1em;
        }

        .info-box {
            background: #f5f5f5;
            border-radius: 8px;
            padding: 20px;
            margin: 20px 0;
            text-align: left;
        }

        .info-box h3 {
            color: #764ba2;
            margin-bottom: 12px;
        }

        .info-box ul {
            list-style: none;
            padding: 0;
        }

        .info-box li {
            padding: 8px 0;
            border-bottom: 1px solid #e0e0e0;
            color: #555;
        }

        .info-box li:last-child {
            border-bottom: none;
        }

        .info-box code {
            background: #e0e0e0;
            padding: 2px 6px;
            border-radius: 4px;
            font-size: 0.9em;
        }

        .counter {
            margin: 24px 0;
        }

        .counter button {
            background: linear-gradient(135deg, #667eea 0%, #764ba2 100%);
            color: white;
            border: none;
            padding: 12px 24px;
            border-radius: 8px;
            font-size: 1em;
            cursor: pointer;
            transition: transform 0.2s, box-shadow 0.2s;
        }

        .counter button:hover {
            transform: translateY(-2px);
            box-shadow: 0 4px 12px rgba(102, 126, 234, 0.4);
        }

        .counter button:active {
            transform: translateY(0);
        }

        #count {
            font-size: 2em;
            font-weight: bold;
            color: #764ba2;
            margin: 16px 0;
        }

        footer {
            margin-top: 24px;
            color: #999;
            font-size: 0.9em;
        }
    </style>
</head>
<body>
    <div class="container">
        <h1>Hello, ServoApp!</h1>
        <p class="subtitle">A Flask app running as a desktop application</p>

        <div class="info-box">
            <h3>How it works</h3>
            <ul>
                <li>Backend: <code>Flask + Gunicorn</code></li>
                <li>Transport: <code>Unix Domain Socket</code></li>
                <li>Frontend: <code>Servo Browser Engine</code></li>
                <li>Config: <code>app.toml</code></li>
            </ul>
        </div>

        <div class="counter">
            <p>Interactive Counter Demo:</p>
            <p id="count">0</p>
            <button onclick="increment()">Click Me!</button>
        </div>

        <footer>
            Powered by ServoApp
        </footer>
    </div>

    <script>
        let count = 0;

        function increment() {
            count++;
            document.getElementById('count').textContent = count;
        }
    </script>
</body>
</html>
"""


@app.route('/')
def index():
    """Main page of the application."""
    return render_template_string(HTML_TEMPLATE)


@app.route('/health')
def health():
    """Health check endpoint."""
    return {'status': 'ok'}


if __name__ == '__main__':
    # For development only - production uses Gunicorn
    app.run(debug=True)
