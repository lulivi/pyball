# Copyright (c) 2026 Luis Liñán
#
# Permission is hereby granted, free of charge, to any person obtaining a copy
# of this software and associated documentation files (the "Software"), to deal
# in the Software without restriction, including without limitation the rights
# to use, copy, modify, merge, publish, distribute, sublicense, and/or sell
# copies of the Software, and to permit persons to whom the Software is
# furnished to do so, subject to the following conditions:
#
# The above copyright notice and this permission notice shall be included in all
# copies or substantial portions of the Software.
#
# THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
# IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
# FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
# AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
# LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM,
# OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE
# SOFTWARE.

default: check

# Every check CI runs but the smoke tests: smoke-docker, smoke-archive and smoke-apk
.PHONY: check
check: license actionlint shellcheck caddyfile fail2ban funnelbot core plugins-check web

# Every source file carries the license header

.PHONY: license
license:
	./scripts/license.sh

# The CI workflow, the shell scripts and the Caddyfile, each checked in its tool's image

.PHONY: actionlint
actionlint:
	docker run --rm -v "$(CURDIR):/repo:ro" -w /repo rhysd/actionlint:latest -color

.PHONY: shellcheck
shellcheck:
	docker run --rm -v "$(CURDIR):/mnt:ro" koalaman/shellcheck:stable $$(git ls-files '*.sh')

# With no club enabled, then with one, on a copy: enabled/ holds funnelbot's state
.PHONY: caddyfile
caddyfile:
	docker run --rm -e DUCKDNS_TOKEN=dummy -v "$(CURDIR)/deploy/caddy/Caddyfile:/check/Caddyfile:ro" \
		-w /check lulivi/pyball-caddy:latest sh -euc '\
		caddy validate --adapter caddyfile --config Caddyfile; \
		mkdir enabled; echo "import club sample 8000" > enabled/sample; \
		caddy validate --adapter caddyfile --config Caddyfile'

# What Caddy logs and what deploy/fail2ban/ takes from it, each program in a container
.PHONY: fail2ban
fail2ban:
	./scripts/check_fail2ban.sh

# funnelbot, deploy/funnelbot/: format check, lint and tests

.PHONY: funnelbot
funnelbot:
	$(MAKE) -C deploy/funnelbot check

# Bundled plugins and the clients they share: each folder's Makefile has check and build

.PHONY: plugins-check
plugins-check:
	for dir in clients/*/ plugins/*/; do $(MAKE) -C "$$dir" check || exit 1; done

.PHONY: plugins-build
plugins-build:
	for dir in clients/*/ plugins/*/; do $(MAKE) -C "$$dir" build || exit 1; done

# The Rust core, core/: format check, lint and tests, the contract suite among them

.PHONY: core
core:
	$(MAKE) -C core check

# The /manage and /match JavaScript, web/: its Vitest tests

.PHONY: web
web:
	cd web && npm ci && npm test

# Docker development

.PHONY: build
build:
	./scripts/docker_build.sh

.PHONY: publish
publish:
	./scripts/docker_build.sh --push

# Build the release image as CI does, then check that it serves /manage, and funnelbot's; BUILD_ARGS go to funnelbot's docker build

.PHONY: smoke-docker
smoke-docker:
	./scripts/docker_build.sh --image pyball-smoke -- --load
	./scripts/smoke_docker.sh "pyball-smoke:$$(./scripts/get_app_version.sh)"
	docker build -f deploy/funnelbot/Dockerfile -t funnelbot-smoke $(BUILD_ARGS) --load .
	docker run --rm funnelbot-smoke 2>&1 | grep -q FUNNEL_BOT_TOKEN

# Build this machine's release archive as CI does, then check that it serves /manage

ARCHIVE ?= dist/pyball-$$(./scripts/get_app_version.sh)-linux-$$(uname -m).tar.gz

.PHONY: smoke-archive
smoke-archive: dist
	./scripts/smoke_archive.sh $(ARCHIVE)

# The release archives of TARGETS, this machine's by default
.PHONY: dist
dist:
	./scripts/dist.sh $(TARGETS)

# Build the Android APK as CI does, then check it on the device or emulator adb reaches

.PHONY: smoke-apk
smoke-apk:
	./scripts/dist.sh android
	./scripts/smoke_apk.sh dist/pyball-$$(./scripts/get_app_version.sh)-android.apk

PYBALL_LOCAL_WORKSPACE ?= ~/g/apps/pyball/configs/test/

.PHONY: run
run:
	PYBALL_LOCAL_WORKSPACE=$(PYBALL_LOCAL_WORKSPACE) ./scripts/run_locally.sh
