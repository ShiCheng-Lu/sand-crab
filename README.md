
Sænd craþ, with my mail server!

now that I have a self hosted mail server, you can send me whatever crap you'd like!

Setup for TLS:
`sh install-cert.sh <domain>` which sets up a certbox certificate and auto renewal for the domain.

this should create a file used by certbot for renewals in `/etc/letsencrypt/renewal/<mail-server-domain>.conf`

Install and start service with `sh install-service.sh`

View logs with `journalctl -u sand-crab -f`

Restart at any time with `sudo systemctl restart sand-crab`

This service is started with the current user permissions.
