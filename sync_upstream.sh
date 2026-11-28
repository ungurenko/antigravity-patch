#!/bin/bash
# Graviton: pull the developer's latest changes and merge them into our fork.
# Our design lives in src/gui/theme.rs, src/gui/widgets.rs and a handful of
# renamed strings, so merges are usually clean. Rebuilds and reinstalls after.
set -eu
cd "$(dirname "$0")"

git fetch upstream
if git merge upstream/main --no-edit; then
    echo "Обновления разработчика влиты."
else
    echo "Конфликт слияния — реши конфликты в помеченных файлах и закоммить."
    exit 1
fi
bash build_macos_app.sh
