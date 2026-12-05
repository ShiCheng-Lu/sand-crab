#!/bin/sh
# Gets a Let's Encrypt certificate for the mail server using the Cloudflare DNS challenge,
# lets the sand-crab service read it through the ssl-cert group, and sets it up to auto renew.
# Run as your normal user (NOT with sudo):  sh install-cert.sh <mail-server-domain>
#   e.g.  sh install-cert.sh mail.shicheng.lu
# Safe to re-run: every step checks or overwrites what an earlier run did.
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
GROUP=ssl-cert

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

# 3. group that may read the certificate; sand-crab.service joins it via SupplementaryGroups.
#    Adding your user too lets you inspect cert/ from a shell (after logging in again or
#    rebooting; step 7 offers a reboot).
if ! getent group "$GROUP" > /dev/null; then
    sudo groupadd --system "$GROUP"
fi
sudo usermod -aG "$GROUP" "$(id -un)"

# 4. create the certificate; certbot's timer renews it automatically.
#    --keep-until-expiring: on a re-run, keep the existing certificate instead of asking.
sudo certbot certonly \
    --dns-cloudflare \
    --dns-cloudflare-credentials "$CREDS" \
    --deploy-hook "systemctl restart sand-crab" \
    --keep-until-expiring \
    -d "$DOMAIN"

# 5. let the group read the certificate (done once; certbot gives each renewed
#    privkeyN.pem the same group and mode as the previous key).
#    Run inside sudo sh -c: archive/ is root-only, so your shell can't expand privkey*.pem.
sudo sh -c "
    # live/ and archive/ are root-only (0700) by default: let the group enter them
    chgrp $GROUP /etc/letsencrypt/live /etc/letsencrypt/archive
    chmod 0750 /etc/letsencrypt/live /etc/letsencrypt/archive
    # the private keys are 0600 root by default: let the group read them
    chgrp $GROUP /etc/letsencrypt/archive/$DOMAIN/privkey*.pem
    chmod 0640 /etc/letsencrypt/archive/$DOMAIN/privkey*.pem
"

# 6. link ./cert -> the live certificate directory, so the server can read cert/fullchain.pem
#    and cert/privkey.pem (the files in live/ are themselves symlinks updated on renewal)
LINK="$DIR/cert"
if [ -e "$LINK" ] && [ ! -L "$LINK" ]; then
    echo "$LINK exists and is not a symlink; remove it and rerun." >&2
    exit 1
fi
ln -sfn "/etc/letsencrypt/live/$DOMAIN" "$LINK"

echo
echo "Certificate files (readable by the $GROUP group):"
echo "  $LINK/fullchain.pem -> /etc/letsencrypt/live/$DOMAIN/fullchain.pem"
echo "  $LINK/privkey.pem   -> /etc/letsencrypt/live/$DOMAIN/privkey.pem"
echo "Re-run 'sh install-service.sh' if sand-crab.service changed."

# 7. new groups only apply to processes started after the change; shells opened through
#    Raspberry Pi Connect inherit its long-running service's groups, so a reboot is the
#    reliable way to get read access to cert/ from your own shell.
if ! id -nG | tr ' ' '\n' | grep -qx "$GROUP"; then
    echo
    echo "Your current session isn't in the $GROUP group yet, so you can't read cert/ until"
    echo "you log in again. A reboot might be required."
    printf "Reboot now? [y/N] "
    read -r ANSWER || ANSWER=
    case "$ANSWER" in
        [yY]|[yY][eE][sS]) sudo reboot ;;
        *) echo "Not rebooting. Reboot later with: sudo reboot" ;;
    esac
fi
