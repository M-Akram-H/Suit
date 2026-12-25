# Sourced by the package build scripts: how a container is run so that what is built in
# it, in the mounted source, belongs to the person who owns the source. DOCKER names the
# program: docker, or podman.
docker="${DOCKER:-docker}"
as_me=(-u "$(id -u):$(id -g)")
if "$docker" --version 2>/dev/null | grep -qi podman; then
    # Without root, Podman maps the person to the container's root and every other user
    # to one that owns nothing outside; keep-id maps them to themselves. SELinux, where
    # it is on, would otherwise keep the container out of the source.
    [ "$(id -u)" = 0 ] || as_me+=(--userns=keep-id)
    as_me+=(--security-opt label=disable)
fi
