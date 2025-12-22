BINARY_BASE=dheft
BUILD_DIR=bin
MAIN_PATH=./cmd/$(BINARY_BASE)

# Build metadata
# VERSION := $(shell git describe --tags --always --dirty)
# COMMIT := $(shell git rev-parse --short HEAD)
# DATE := $(shell date +%Y-%m-%dT%H:%M:%S%z)
# LDFLAGS := -ldflags "-X main.version=$(VERSION) -X main.commit=$(COMMIT) -X main.date=$(DATE) -w -s"
LDFLAGS=-ldflags "-w -s"

# 
BINARY_NAME=$(BINARY_BASE)
MKDIR_CMD=mkdir -p $(BUILD_DIR)
CLEAN_CMD=rm -rf $(BUILD_DIR)
EXT=

# OS detection for Windows
ifeq ($(OS),Windows_NT)
    EXT=.exe
    BINARY_NAME=$(BINARY_BASE)$(EXT)
    MKDIR_CMD=if not exist $(BUILD_DIR) mkdir $(BUILD_DIR)
    CLEAN_CMD=if exist $(BUILD_DIR) rd /s /q $(BUILD_DIR)
endif

# .PHONY
.PHONY: all build run test clean deps build-linux build-windows help

all: build

# --- Build commands ---

# Building the binary
build:
	@echo "Detected OS: $(OS)"
	@echo "Building $(BINARY_NAME)..."
	@$(MKDIR_CMD)
	go build $(LDFLAGS) -o $(BUILD_DIR)/$(BINARY_NAME) $(MAIN_PATH)

# Running without building
run:
	go run $(MAIN_PATH)

# --- Quality Assurance ---

# Running tests (with race detector)
test:
	@echo "Running tests..."
	go test -v ./...

# --- Maintenance ---

# Dependency management (go.mod)
deps:
	go mod tidy
	go mod verify

# Cleaning
clean:
	@echo "Cleaning..."
	@$(CLEAN_CMD)
	go clean

# --- Cross-Compilation ---

build-linux:
	set GOOS=linux&&set GOARCH=amd64&&go build $(LDFLAGS) -o $(BUILD_DIR)/$(BINARY_NAME)-linux $(MAIN_PATH)

build-windows:
	set GOOS=windows&&set GOARCH=amd64&&go build $(LDFLAGS) -o $(BUILD_DIR)/dheft-windows.exe $(MAIN_PATH)

# --- Help ---
help:
	@echo "Available commands:"
	@echo "  make build    - Build binary into bin/ directory"
	@echo "  make run      - Run the application without building"
	@echo "  make test     - Run tests"
	@echo "  make clean    - Remove binaries and cache"
	@echo "  make deps     - Update and tidy modules"
	@echo "  make build-linux / build-windows - Cross-compile"