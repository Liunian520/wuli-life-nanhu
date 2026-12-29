<?php
declare(strict_types=1);
require __DIR__ . '/nanhu-session.php';

$dir = sys_get_temp_dir() . '/nanhu-check-' . bin2hex(random_bytes(8));
mkdir($dir, 0700);
function check($ok) { if (!$ok) throw new RuntimeException('seat contract'); }
function request($op, $n, $time) {
    global $dir;
    return seat($dir, $op, hash('sha256', (string)$n), $time)[0];
}
try {
    check(currentRelease($dir) === null);
    foreach (['../older', 'ffffffffffffffff/','1234567890123456 extra','bad'] as $bad) {
        file_put_contents("$dir/current", $bad);
        check(currentRelease($dir) === null);
    }
    file_put_contents("$dir/current", "1234567890abcdef\n");
    check(currentRelease($dir) === '1234567890abcdef');
    $t = 1000;
    for ($i = 0; $i < BURST; $i++) check(request('join', $i, $t) === 200);
    check(request('join', BURST, $t) === 429);
    check(request('join', 0, $t) === 200);
    for ($i = BURST; $i < SEATS; $i++) {
        $t += START_INTERVAL;
        if ($i % 24 === 0) {
            for ($j = 0; $j < $i; $j++) check(request('beat', $j, $t) === 200);
        }
        check(request('join', $i, $t) === 200);
    }
    $t += 10;
    check(request('join', SEATS, $t) === 429);
    check(budget(1.3, 2e9) === [40, 9]);
    check(budget(1.9, 2e9)[0] === 0);
    check(budget(0.2, 3e8)[0] === 0);
    check(seat($dir, 'beat', hash('sha256', '0'), $t, [0, 12])[0] === 200);
    check(seat($dir, 'join', hash('sha256', 'other'), $t, [0, 12])[0] === 503);
    $times = [];
    for ($i = 0; $i < SEATS; $i++) {
        $a = hrtime(true);
        check(request('beat', $i, $t) === 200);
        $times[] = (hrtime(true) - $a) / 1e6;
    }
    check(request('leave', 0, $t) === 200);
    check(request('join', SEATS, $t) === 200);
    check(request('beat', 0, $t) === 409);
    check(request('beat', 1, $t + TTL) === 409);
    check(request('join', 1, $t + TTL) === 200);
    $fp = fopen("$dir/lock", 'c');
    flock($fp, LOCK_EX);
    $blocked = false;
    try { request('join', 2, $t); } catch (RuntimeException $e) { $blocked = true; }
    check($blocked);
    fclose($fp);
    sort($times);
    echo 'PASS capacity, burst, idempotence, renewals, release, expiry, lock; local file p95 ms ',
         round($times[(int)floor(count($times)*.95)], 3), PHP_EOL;
} finally {
    foreach (['current','lock','seats.json','seats.json.new'] as $file) if (is_file("$dir/$file")) unlink("$dir/$file");
    rmdir($dir);
}
