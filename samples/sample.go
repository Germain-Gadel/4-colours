// 4 Colours sample: Go
// Comments should be grey.
package main

import (
	"errors"
	"fmt"
	"os"
	"strings"
	"sync"
	"time"
)

// Constants and iota: numbers orange, strings magenta.
const (
	MaxPoints = 42
	Greeting  = "Hello, world!\n" // escape characters: pink-red
)

type Colour int

const (
	Red Colour = iota
	Green
	Blue
	Orange
)

// Structs and interfaces: blue (types).
type Point struct {
	X, Y float64
	Tag  string `json:"tag,omitempty"` // struct tag (raw string)
}

type Shape interface {
	Area() float64
}

type Rect struct{ W, H float64 }

// Methods: receiver and parameters soft yellow where declared.
func (r Rect) Area() float64 {
	return r.W * r.H
}

func (c Colour) String() string {
	switch c {
	case Red:
		return "red"
	case Green:
		return "green"
	default:
		return "other"
	}
}

// Generics (Go 1.18+).
func Map[T, U any](items []T, fn func(T) U) []U {
	out := make([]U, 0, len(items))
	for _, item := range items {
		out = append(out, fn(item))
	}
	return out
}

var ErrEmpty = errors.New("empty input")

// Multiple return values and error handling.
func parseName(input string) (string, error) {
	name := strings.TrimSpace(input)
	if name == "" {
		return "", fmt.Errorf("parse: %w", ErrEmpty)
	}
	return name, nil
}

func main() {
	// Keywords (func, if, for, range, go, defer, select): bold red.
	defer fmt.Println("done")

	enabled := true // true / false / nil: orange
	var shape Shape = Rect{W: 2, H: 3}
	var nothing *Point = nil
	raw := `raw string with "quotes" and \n`
	letter := 'c'

	counts := map[string]int{}
	for _, word := range []string{"red", "green", "blue", "red"} {
		counts[word]++
	}

	if name, err := parseName("  4 Colours "); err != nil && enabled {
		fmt.Fprintln(os.Stderr, "error:", err)
	} else {
		fmt.Printf("%s %v %.1f %v %s %c\n", name, counts, shape.Area(), nothing == nil, raw, letter)
	}

	// Goroutines, channels, WaitGroup and select.
	var wg sync.WaitGroup
	results := make(chan int, 3)
	for i := 0; i < 3; i++ {
		wg.Add(1)
		go func(n int) {
			defer wg.Done()
			results <- n * n
		}(i)
	}
	wg.Wait()
	close(results)

	select {
	case v := <-results:
		fmt.Println("first result:", v)
	case <-time.After(time.Second):
		fmt.Println("timeout")
	}

	labels := Map([]Colour{Red, Green, Blue}, func(c Colour) string { return c.String() })
	fmt.Println(Greeting, MaxPoints, labels)

	// Bracket pairs: yellow, magenta, blue, green, orange, cyan.
	_ = [][]int{{1, (2 + (3 * (4 - 5)))}}
}
