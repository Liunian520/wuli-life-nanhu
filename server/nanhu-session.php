<?php
declare(strict_types=1);

// Single-origin, short-lived Web seats. Run behind the site's existing PHP pool.
// Do not use Laravel sessions or open a database connection for heartbeats.
const SEATS = 80;
const TTL = 120;
const BURST = 4;
const START_INTERVAL = 3;
const SITE = 'https://app.liunianai.cn';

// On this two-core host slow arrivals before saturation. Current players
// keep their leases even when the soft limit temporarily falls below usage.
function budget(float $load, float $disk): array
{
    if ($load >= 1.8 || $disk < 536870912) return [0, 12];
    if ($load >= 1.2 || $disk < 1073741824) return [40, 9];
    return [SEATS, START_INTERVAL];
}

function seat(string $dir, string $op, string $token, int $now, ?array $limits = null): array
{
    $lock = fopen("$dir/lock", 'c');
    if (!$lock || !flock($lock, LOCK_EX | LOCK_NB)) {
        throw new RuntimeException('busy');
    }
    try {
        $path = "$dir/seats.json";
        $state = is_file($path)
            ? json_decode(file_get_contents($path), true, 8, JSON_THROW_ON_ERROR)
            : ['active' => [], 'credit' => BURST, 'time' => $now];
        $active = array_filter($state['active'], static fn($until) => $until > $now);
        [$cap, $interval] = $limits ?? [SEATS, START_INTERVAL];
        $credit = $state['credit'];
        $last = $state['time'];
        $id = hash('sha256', $token);
        if ($op === 'leave') {
            if (!isset($active[$id])) return [200, ['released' => true]];
            unset($active[$id]);
        } elseif (!isset($active[$id])) {
            if ($op !== 'join') return [409, ['retry' => 1]];
            if ($cap === 0) return [503, ['retry' => 30]];
            if (count($active) >= $cap) return [429, ['full' => true, 'retry' => 22]];
            $credit = min(BURST, $credit + max(0, $now - $last) / $interval);
            $last = $now;
            if ($credit < 1) return [429, ['full' => false, 'retry' => $interval]];
            $credit -= 1;
            $active[$id] = $now + TTL;
        } else {
            $active[$id] = $now + TTL;
        }
        $data = json_encode(['active' => $active, 'credit' => $credit, 'time' => $last], JSON_THROW_ON_ERROR);
        if (file_put_contents("$path.new", $data) !== strlen($data) || !rename("$path.new", $path)) {
            throw new RuntimeException('cannot save');
        }
        return [200, $op === 'leave' ? ['released' => true] : ['ttl' => TTL]];
    } finally {
        fclose($lock);
    }
}

// The release pointer is switched atomically after a complete site is
// reachable. A lookup consumes neither a seat nor a start-rate token.
function currentRelease(string $dir): ?string
{
    $value = @file_get_contents("$dir/current", false, null, 0, 18);
    return is_string($value) && preg_match('/^[a-f0-9]{16}\n?$/D', $value) === 1
        ? trim($value) : null;
}

if (PHP_SAPI === 'cli') return;
ini_set('display_errors', '0');
header('Content-Type: application/json; charset=utf-8');
header('Cache-Control: private, no-store, max-age=0');
if (($_SERVER['REQUEST_METHOD'] ?? '') !== 'POST' ||
    ($_SERVER['HTTP_ORIGIN'] ?? '') !== SITE ||
    (int)($_SERVER['CONTENT_LENGTH'] ?? 0) > 256) {
    http_response_code(403);
    exit;
}
$payload = json_decode(file_get_contents('php://input', false, null, 0, 257), true, 4);
$op = $payload['op'] ?? '';
$token = $payload['token'] ?? '';
$dir = dirname(__DIR__) . '/storage/app/nanhu-web';
if ($op === 'version' || ($op === 'join' && isset($payload['build']))) {
    $current = currentRelease($dir);
    if ($current === null) {
        http_response_code(503);
        echo '{"retry":10}';
        exit;
    }
    if ($op === 'version' || $payload['build'] !== $current) {
        echo json_encode(['current' => $current]);
        exit;
    }
}
if (!in_array($op, ['join', 'beat', 'leave'], true) || !is_string($token) ||
    preg_match('/^[0-9a-f]{64}$/D', $token) !== 1) {
    http_response_code(400);
    exit;
}
try {
    $limits = null;
    if ($op === 'join') {
        $load = function_exists('sys_getloadavg') ? sys_getloadavg() : false;
        $disk = function_exists('disk_free_space') ? disk_free_space($dir) : false;
        $limits = budget($load[0] ?? 1.2, $disk === false ? 536870912 : $disk);
    }
    [$status, $body] = seat($dir, $op, $token, time(), $limits);
} catch (Throwable $e) {
    $status = 503;
    $body = ['retry' => 10];
}
http_response_code($status);
if (isset($body['retry'])) header('Retry-After: ' . $body['retry']);
echo json_encode($body);
