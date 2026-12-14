#!/bin/sh
# Sets the landing page up on the server, or brings it to the state of this folder. As root, as often as you like.
# The folder is the repository's `site/server`, copied to /root/queskat-site.
set -eu
cd /root/queskat-site
chown -R root:root .
id queskat-site > /dev/null 2>&1 || useradd --system --no-create-home --home-dir /srv/queskat-site --shell /usr/sbin/nologin queskat-site
install -d -m 755 /srv/queskat-site
install -d -m 755 -o queskat-site -g queskat-site /srv/queskat-site/html
install -d -m 700 -o queskat-site -g queskat-site /srv/queskat-site/repo
install -m 755 fetch.sh /srv/queskat-site/fetch.sh
runuser -u queskat-site -- /srv/queskat-site/fetch.sh
install -m 644 cron /etc/cron.d/queskat-site
docker compose pull -q
docker compose up -d --force-recreate
