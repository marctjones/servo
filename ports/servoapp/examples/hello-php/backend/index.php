<?php
/**
 * Hello PHP - ServoApp Demo
 *
 * A minimal PHP application demonstrating ServoApp's
 * language-agnostic desktop application framework.
 */

// Simple router
$uri = $_SERVER['REQUEST_URI'] ?? '/';
$path = parse_url($uri, PHP_URL_PATH);

switch ($path) {
    case '/':
    case '/index.php':
        renderHomePage();
        break;
    case '/health':
        header('Content-Type: application/json');
        echo json_encode(['status' => 'ok']);
        break;
    case '/api/info':
        header('Content-Type: application/json');
        echo json_encode([
            'php_version' => PHP_VERSION,
            'server' => $_SERVER['SERVER_SOFTWARE'] ?? 'PHP-FPM',
            'timestamp' => date('c')
        ]);
        break;
    default:
        http_response_code(404);
        echo "Not Found";
        break;
}

function renderHomePage() {
    ?>
<!DOCTYPE html>
<html lang="en">
<head>
    <meta charset="UTF-8">
    <meta name="viewport" content="width=device-width, initial-scale=1.0">
    <title>Hello PHP</title>
    <style>
        * {
            box-sizing: border-box;
            margin: 0;
            padding: 0;
        }

        body {
            font-family: -apple-system, BlinkMacSystemFont, 'Segoe UI', Roboto, Oxygen, Ubuntu, sans-serif;
            background: linear-gradient(135deg, #4facfe 0%, #00f2fe 100%);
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
            color: #4facfe;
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

        .server-info {
            margin: 24px 0;
        }

        .server-info button {
            background: linear-gradient(135deg, #4facfe 0%, #00f2fe 100%);
            color: white;
            border: none;
            padding: 12px 24px;
            border-radius: 8px;
            font-size: 1em;
            cursor: pointer;
            transition: transform 0.2s, box-shadow 0.2s;
        }

        .server-info button:hover {
            transform: translateY(-2px);
            box-shadow: 0 4px 12px rgba(79, 172, 254, 0.4);
        }

        .server-info button:active {
            transform: translateY(0);
        }

        #server-data {
            margin-top: 16px;
            padding: 12px;
            background: #f0f0f0;
            border-radius: 8px;
            font-family: monospace;
            font-size: 0.85em;
            text-align: left;
            display: none;
        }

        footer {
            margin-top: 24px;
            color: #999;
            font-size: 0.9em;
        }

        .php-version {
            color: #4facfe;
            font-weight: bold;
        }
    </style>
</head>
<body>
    <div class="container">
        <h1>Hello, ServoApp!</h1>
        <p class="subtitle">A PHP app running as a desktop application</p>

        <div class="info-box">
            <h3>How it works</h3>
            <ul>
                <li>Backend: <code>PHP <?= PHP_VERSION ?></code></li>
                <li>Server: <code>PHP-FPM</code></li>
                <li>Transport: <code>Unix Domain Socket</code></li>
                <li>Frontend: <code>Servo Browser Engine</code></li>
                <li>Config: <code>app.toml</code></li>
            </ul>
        </div>

        <div class="server-info">
            <p>Fetch Server Info:</p>
            <button onclick="fetchInfo()">Get PHP Info</button>
            <div id="server-data"></div>
        </div>

        <footer>
            Powered by ServoApp | PHP <span class="php-version"><?= PHP_VERSION ?></span>
        </footer>
    </div>

    <script>
        async function fetchInfo() {
            const dataDiv = document.getElementById('server-data');
            dataDiv.style.display = 'block';
            dataDiv.textContent = 'Loading...';

            try {
                const response = await fetch('/api/info');
                const data = await response.json();
                dataDiv.textContent = JSON.stringify(data, null, 2);
            } catch (error) {
                dataDiv.textContent = 'Error: ' + error.message;
            }
        }
    </script>
</body>
</html>
<?php
}
