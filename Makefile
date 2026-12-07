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

# Every check CI runs
.PHONY: check
check: license funnelbot core plugins-check contract web

# Every source file carries the license header

.PHONY: license
license:
	./scripts/license.sh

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

# The Rust core, core/: format check, lint and tests

.PHONY: core
core:
	$(MAKE) -C core check

# The contract suite, against the Rust core

.PHONY: contract
contract:
	cargo build --manifest-path core/Cargo.toml --locked
	$(MAKE) -C contract check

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

# Build the release image as CI does, then check that it serves /manage, and funnelbot's; BUILD_ARGS go to docker build

.PHONY: docker-smoke
docker-smoke:
	./scripts/docker_build.sh --image pyball-smoke -- --load $(BUILD_ARGS)
	./scripts/smoke_docker.sh "pyball-smoke:$$(./scripts/get_app_version.sh)"
	docker build -f deploy/funnelbot/Dockerfile -t funnelbot-smoke $(BUILD_ARGS) --load .
	docker run --rm funnelbot-smoke 2>&1 | grep -q FUNNEL_BOT_TOKEN

# Build this machine's release tarball as CI does, then check that it serves /manage

.PHONY: tarball-smoke
tarball-smoke:
	./scripts/dist.sh
	./scripts/smoke_tarball.sh "dist/pyball-$$(./scripts/get_app_version.sh)-linux-$$(uname -m).tar.gz"

.PHONY: run
run:
	PYBALL_LOCAL_WORKSPACE=~/g/apps/pyball/configs/test/ ./scripts/run_locally.sh
