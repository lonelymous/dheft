package main

import (
	"flag"
	"fmt"
	"os"
	"path/filepath"
	"runtime"
	"sort"
	"sync"
	"sync/atomic"
	"time"
)

// Entry holds the result for final sorting
type Entry struct {
	Path string
	Size uint64
}

// Global semaphore to limit concurrency (prevents too many file descriptors/goroutines)
var sem chan struct{}

func main() {
	// Parse Arguments
	threadsPtr := flag.Int("threads", runtime.NumCPU(), "Number of threads to use")
	followPtr := flag.Bool("follow", false, "Follow symbolic links")
	sortPtr := flag.Bool("sort", false, "Sort the output at the end by size descending")

	flag.Parse()

	root := "."

	// Override root if positional argument provided
	if flag.NArg() > 0 {
		root = flag.Arg(0)
	}

	info, err := os.Stat(root)
	if err != nil || !info.IsDir() {
		fmt.Fprintln(os.Stderr, "Path must be an existing directory")
		os.Exit(1)
	}

	// Configure Parallelism
	// We use a buffered channel as a semaphore.
	// We allow 2x CPU count for IO-heavy operations to saturate the disk.
	maxWorkers := *threadsPtr * 2
	sem = make(chan struct{}, maxWorkers)

	start := time.Now()

	// Read Top-Level Directory
	entries, err := os.ReadDir(root)
	if err != nil {
		fmt.Fprintf(os.Stderr, "Failed to read directory: %v\n", err)
		os.Exit(1)
	}

	var totalSize atomic.Uint64
	var printMu sync.Mutex
	var resultsMu sync.Mutex
	var results []Entry

	var wg sync.WaitGroup

	// Process Top-Level Entries in Parallel
	for _, entry := range entries {
		wg.Add(1)

		go func(e os.DirEntry) {
			defer wg.Done()

			fullPath := filepath.Join(root, e.Name())
			var size uint64

			// Determine if it's a file or directory
			// Note: os.ReadDir gives us Type info for free (mostly)
			isDir := e.IsDir()

			// If following symlinks, we must Stat to check if the target is a dir
			if *followPtr {
				info, err := os.Stat(fullPath)
				if err == nil {
					isDir = info.IsDir()
					if !isDir {
						size = uint64(info.Size())
					}
				}
			} else {
				// If not following, use Lstat info (already in DirEntry)
				info, err := e.Info()
				if err == nil && !isDir {
					size = uint64(info.Size())
				}
			}

			if isDir {
				size = dirSize(fullPath, *followPtr)
			}

			// Accumulate Total
			totalSize.Add(size)

			// Live Output (Thread Safe)
			printMu.Lock()
			fmt.Printf("%-12d %12s %s\n", size, humanize(size), fullPath)
			printMu.Unlock()

			// Store for sorting
			resultsMu.Lock()
			results = append(results, Entry{Path: fullPath, Size: size})
			resultsMu.Unlock()

		}(entry)
	}

	wg.Wait()

	// Final Summary
	fmt.Println("---------------------------------------------------------------")
	finalTotal := totalSize.Load()
	fmt.Printf("%-12d %12s %s\n", finalTotal, humanize(finalTotal), "TOTAL")

	// Sorted Output
	if *sortPtr {
		fmt.Println("\nSorted output by size descending:")
		sort.Slice(results, func(i, j int) bool {
			return results[i].Size > results[j].Size
		})
		for _, r := range results {
			fmt.Printf("%-12d %12s %s\n", r.Size, humanize(r.Size), r.Path)
		}
	}

	fmt.Printf("Elapsed: %v\n", time.Since(start))
}

// dirSize recursively calculates size.
// It uses a "Try Acquire" semaphore pattern to be parallel where possible,
// but falls back to serial execution if the worker pool is full.
func dirSize(path string, follow bool) uint64 {
	entries, err := os.ReadDir(path)
	if err != nil {
		return 0
	}

	var size uint64
	var wg sync.WaitGroup
	var mu sync.Mutex // Protects size accumulation from goroutines

	for _, e := range entries {
		ePath := filepath.Join(path, e.Name())

		isDir := e.IsDir()
		var fileSize uint64

		if follow {
			info, err := os.Stat(ePath)
			if err == nil {
				isDir = info.IsDir()
				if !isDir {
					fileSize = uint64(info.Size())
				}
			}
		} else {
			info, err := e.Info()
			if err == nil && !isDir {
				fileSize = uint64(info.Size())
			}
		}

		if isDir {
			// Try to acquire a token from the semaphore.
			select {
			case sem <- struct{}{}:
				// Acquired! Spawn a goroutine.
				wg.Add(1)
				go func(p string) {
					defer wg.Done()
					defer func() { <-sem }() // Release token

					subSize := dirSize(p, follow)

					mu.Lock()
					size += subSize
					mu.Unlock()
				}(ePath)
			default:
				// This prevents spawning 100k goroutines and keeps memory low.
				size += dirSize(ePath, follow)
			}
		} else {
			size += fileSize
		}
	}

	wg.Wait()
	return size
}

// humanize converts bytes to human readable string
func humanize(bytes uint64) string {
	if bytes < 1024 {
		return fmt.Sprintf("%d B", bytes)
	}
	units := []string{"B", "KB", "MB", "GB", "TB"}
	i := 0
	val := float64(bytes)
	for val >= 1024.0 && i < len(units)-1 {
		val /= 1024.0
		i++
	}
	return fmt.Sprintf("%.2f %s", val, units[i])
}
