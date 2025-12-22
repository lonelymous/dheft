package main

import "testing"

func TestSanity(t *testing.T) {
	expected := 1
	got := 1

	if got != expected {
		t.Errorf("Mathematics error: %d is not equal to %d", got, expected)
	}
}
