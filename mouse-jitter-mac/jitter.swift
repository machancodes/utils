// Nudges the mouse 1px and back every `period` seconds, so apps that watch
// system idle time (e.g. Teams) don't go "Away".
//
// Usage: ./jitter [period]
//   period  Seconds between jiggles (default 60; non-numeric values fall back to 60).
// Requires Accessibility permission for the terminal running it.

import CoreGraphics
import Foundation

let period = Double(CommandLine.arguments.dropFirst().first ?? "") ?? 60

func currentLocation() -> CGPoint {
    CGEvent(source: nil)?.location ?? .zero
}

func move(to point: CGPoint) {
    CGEvent(mouseEventSource: nil, mouseType: .mouseMoved,
            mouseCursorPosition: point, mouseButton: .left)?
        .post(tap: .cghidEventTap)
}

func jiggle() {
    let p = currentLocation()
    move(to: CGPoint(x: p.x + 1, y: p.y))
    usleep(50_000)
    move(to: p)
    print("\(Date()): jiggled")
}

setvbuf(stdout, nil, _IOLBF, 0)
signal(SIGINT) { _ in print("\nStopped."); exit(0) }

print("Jittering every \(Int(period))s. Ctrl+C to stop.")

while true {
    jiggle()
    Thread.sleep(forTimeInterval: period)
}
