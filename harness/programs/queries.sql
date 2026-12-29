CREATE TABLE customers(id INTEGER PRIMARY KEY, name TEXT NOT NULL, city TEXT, credit REAL);
CREATE TABLE orders(id INTEGER PRIMARY KEY, customer INTEGER, day INTEGER, total REAL, note TEXT);
WITH RECURSIVE n(i) AS (SELECT 1 UNION ALL SELECT i + 1 FROM n WHERE i < 2000)
INSERT INTO customers
SELECT i, 'Customer ' || (i * 7919 % 10007), substr('TokyoOsakaKyotoIzumoChiba', 1 + (i * 31 % 5) * 5, 5), (i * 7717 % 100000) / 100.0
FROM n;
WITH RECURSIVE n(i) AS (SELECT 1 UNION ALL SELECT i + 1 FROM n WHERE i < 30000)
INSERT INTO orders
SELECT i, 1 + i * 7919 % 2000, i * 104729 % 365, (i * 15485863 % 1000000) / 100.0,
  printf('%08x-%s', i * 2654435761 % 4294967296, CASE i % 3 WHEN 0 THEN 'gift' WHEN 1 THEN 'express delivery' ELSE NULL END)
FROM n;
CREATE INDEX orders_customer ON orders(customer, day);
ANALYZE;

SELECT city, count(*), round(sum(total), 2), avg(credit), max(note)
FROM customers JOIN orders ON customers.id = customer
WHERE day BETWEEN 30 AND 200
GROUP BY city ORDER BY 3 DESC;

SELECT name, (SELECT count(*) FROM orders WHERE customer = customers.id AND total > 5000) AS large
FROM customers ORDER BY large DESC, name LIMIT 20;

SELECT count(*), min(note), max(length(note)) FROM orders WHERE note LIKE '%ab%c%' OR note GLOB '[0-3]*gift';

SELECT customer, day, total, place
FROM (SELECT *, rank() OVER (PARTITION BY customer ORDER BY total DESC, id) AS place FROM orders)
WHERE place <= 2 AND customer % 97 = 0 ORDER BY customer, place;

SELECT DISTINCT substr(note, 1, 2) AS head FROM orders
EXCEPT SELECT printf('%02x', day) FROM orders WHERE day < 256 AND id % 97 = 0
ORDER BY head;

UPDATE orders SET total = total * 1.1, note = upper(note) WHERE day % 7 = 0;
DELETE FROM orders WHERE id % 5 = 0;
SELECT count(*), sum(day), round(total(total), 3) FROM orders;

SELECT group_concat(substr(note, 1, 3), '') FROM (SELECT note FROM orders ORDER BY note COLLATE NOCASE, id LIMIT 500);

WITH RECURSIVE
  x(cx) AS (SELECT -2.0 UNION ALL SELECT cx + 0.1 FROM x WHERE cx < 0.6),
  y(cy) AS (SELECT -1.0 UNION ALL SELECT cy + 0.2 FROM y WHERE cy < 1.0),
  z(n, cx, cy, a, b) AS (
    SELECT 0, cx, cy, 0.0, 0.0 FROM x, y
    UNION ALL SELECT n + 1, cx, cy, a * a - b * b + cx, 2.0 * a * b + cy FROM z WHERE a * a + b * b < 4.0 AND n < 28)
SELECT cy, group_concat(substr(' .+*#', 1 + min(steps / 7, 4), 1), '')
FROM (SELECT cy, cx, max(n) AS steps FROM z GROUP BY cy, cx ORDER BY cy, cx) GROUP BY cy;

PRAGMA integrity_check;
