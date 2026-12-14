#!/bin/sh
# Fetches the newest nginx image and restarts the landing page only if there is a new one.
# Runs on Sundays at 04:20 (/etc/cron.d/queskat-site). Messages: journalctl -t queskat-site
cd /root/queskat-site || exit 1
docker compose pull -q && docker compose up -d 2>&1
sleep 3
docker exec queskat-site-web-1 nginx -v 2>&1
docker exec queskat-site-web-1 wget -q -T 5 -O /dev/null http://127.0.0.1:8080/ && echo "the page answers" || echo "ERROR: the page does not answer"
