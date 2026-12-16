FROM debian:trixie-slim AS base
RUN dpkg --add-architecture arm64 && dpkg --add-architecture armhf

FROM base AS demo
RUN apt-get update && apt-get install -y --no-install-recommends \
    gcc-aarch64-linux-gnu gcc-arm-linux-gnueabihf \
    libc6-dev-arm64-cross libc6-dev-armhf-cross \
    && mkdir /sdk && cd /sdk \
    && apt-get download libsdl2-dev:arm64 libsdl2-dev:armhf libsdl2-2.0-0:arm64 libsdl2-2.0-0:armhf \
    && for pkg in *.deb; do dpkg-deb -x "$pkg" .; done
COPY simulator/demo.c /
RUN set -e; for arch in aarch64-linux-gnu arm-linux-gnueabihf; do \
    "$arch-gcc" -O2 -Wall -Wextra -Werror -I/sdk/usr/include -I/sdk/usr/include/"$arch" \
    /demo.c -L/sdk/usr/lib/"$arch" -lSDL2 -Wl,--allow-shlib-undefined -o "/demo-$arch"; done

FROM base
RUN apt-get update && apt-get install -y --no-install-recommends \
    qemu-user xvfb xdotool x11-utils \
    libsdl2-2.0-0:arm64 libgl1-mesa-dri:arm64 libgl1:arm64 libegl1:arm64 libgles2:arm64 \
    libsdl2-2.0-0:armhf libgl1-mesa-dri:armhf libgl1:armhf libegl1:armhf libgles2:armhf \
    libudev1:arm64 libudev1:armhf libxkbcommon-x11-0:arm64 libxkbcommon-x11-0:armhf \
    && rm -rf /var/lib/apt/lists/* \
    && install -d -m 1777 /tmp/.X11-unix
COPY --from=demo /demo-* /opt/
COPY simulator/start.sh /opt/
ENV DISPLAY=:99 HOME=/tmp SDL_AUDIODRIVER=dummy SDL_VIDEODRIVER=x11 \
    LIBGL_ALWAYS_SOFTWARE=1 GALLIUM_DRIVER=softpipe \
    MESA_GL_VERSION_OVERRIDE=2.1 MESA_GLES_VERSION_OVERRIDE=2.0
WORKDIR /game
USER 1000:1000
ENTRYPOINT ["bash", "/opt/start.sh"]
