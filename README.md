
Sænd craþ, with my mail server!

now that I have a self hosted mail server, you can send me whatever crap you'd like!

Setup for TLS:

create cloudflare env variable and fill in with a Cloudflare token with the Edit zone DNS permission, this file also should only be readable by superuser
`cp cloudflare.env.example cloudflare.env && sudo chmod 600 cloudflare.env`

install certbox + the cloudflare extention used for DNS challenge
`sudo apt install certbot python3-certbot-dns-cloudflare`

configure certbot to create a certificate and auto renew
`sudo certbot certonly --dns-cloudflare --dns-cloudflare-credentials cloudflare.env  --deploy-hook "systemctl restart sand-crab" -d <mail-server-domain>`

this should create a file used by certbot for renewals in `/etc/letsencrypt/renewal/<mail-server-domain>.conf`

Install and start service with `sh install-service.sh`

View logs with `journalctl -u sand-crab -f`

Restart at any time with `sudo systemctl restart sand-crab`
