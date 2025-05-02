package main

import (
	"math/bits"
	"testing"
)

func chew(b []byte, difficulty uint) bool {
	i := len(b) - 1
	for ; difficulty >= 8; i-- {
		if b[i] != 0 {
			return false
		}
		difficulty -= 8
	}
	if difficulty > 0 {
		mask := byte(1<<(8-difficulty)) & 0xFF
		if b[i]&mask == 1 {
			return false
		}
	}
	return true
}

func BenchmarkChew(b *testing.B) {
	b.ReportAllocs()
	for b.Loop() {
		bb := []byte{0, 0, 0, 0, 0, 0, 1, 0, 0}
		if !chew(bb, 8) {
			b.Error("chew failed")
		}
	}
}

func BenchmarkTrailingZeroes(b *testing.B) {
	b.ReportAllocs()
	for b.Loop() {
		bits.TrailingZeros(0xFF0000)
	}
}

// func other(b []byte, difficulty uint) bool {
// 	for i := len(b) - 1; i >= 0; i-- {
// 		for j := 0; j < 8; j++ {
// 			if b[i]&(1<<j) != 0 {
// 				return false
// 			}
// 			difficulty--
// 		}
// 	}
// 	return false
// }

// func BenchmarkOther(b *testing.B) {
// 	b.ReportAllocs()
// 	for b.Loop() {
// 		bb := []byte{0, 0, 0, 0, 0, 0, 1, 0, 0}
// 		if !other(bb, 8) {
// 			b.Error("other failed")
// 		}
// 	}
// }
