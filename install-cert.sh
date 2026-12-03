#!/bin/sh
# Gets a Let's Encrypt certificate for the mail server using the Cloudflare DNS challenge,
# and sets it up to auto renew (restarting sand-crab after each renewal).
# Run as your normal user (NOT with sudo):  sh install-cert.sh <mail-server-domain>
#   e.g.  sh install-cert.sh mail.shicheng.lu
set -eu

if [ "$#" -ne 1 ]; then
    echo "usage: sh install-cert.sh <mail-server-domain>" >&2
    exit 1
fi
DOMAIN=$1

if [ "$(id -u)" -eq 0 ]; then
    echo "Run this as your normal user, not with sudo; it calls sudo itself where needed." >&2
    exit 1
fi

# repo directory = the directory this script lives in
DIR=$(CDPATH= cd -- "$(dirname -- "$0")" && pwd)
# absolute path: certbot saves it for future renewals, which run from a different directory
CREDS="$DIR/cloudflare.env"

# 1. Cloudflare API token (needs the "Edit zone DNS" permission), readable only by root
if [ ! -f "$CREDS" ]; then
    printf "Cloudflare API token (Edit zone DNS permission): "
    stty -echo                      # don't show the token while typing
    read -r TOKEN
    stty echo
    echo
    if [ -z "$TOKEN" ]; then
        echo "No token entered." >&2
        exit 1
    fi
    # same format as cloudflare.env.example
    echo "dns_cloudflare_api_token=$TOKEN" | sudo tee "$CREDS" > /dev/null
fi
sudo chown root:root "$CREDS"
sudo chmod 600 "$CREDS"

# 2. certbot + the Cloudflare plugin used for the DNS challenge
sudo apt install -y certbot python3-certbot-dns-cloudflare

# 3. create the certificate; certbot's timer renews it automatically, and the deploy hook
#    is saved with this certificate so only its renewals restart sand-crab
sudo certbot certonly \
    --dns-cloudflare \
    --dns-cloudflare-credentials "$CREDS" \
    --deploy-hook "systemctl restart sand-crab" \
    -d "$DOMAIN"

echo
echo "Certificate files:"
echo "  /etc/letsencrypt/live/$DOMAIN/fullchain.pem"
echo "  /etc/letsencrypt/live/$DOMAIN/privkey.pem"
echo "Test renewal with:  sudo certbot renew --dry-run"
