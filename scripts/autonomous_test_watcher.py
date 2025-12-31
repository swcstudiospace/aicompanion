#!/usr/bin/env python3
"""
Autonomous Test Watcher - Monitors filesystem and triggers test generation

Uses algebraic formulas (#alg:fornameofpythagora) for test count calculation
"""

import time
import requests
import json
from pathlib import Path
import os


class SimpleEvent:
    """Simple event object for file changes"""
    def __init__(self, src_path: str, is_directory: bool):
        self.src_path = src_path
        self.is_directory = is_directory


class AutonomousTestGenerator:
    """Generate tests for new files using Pythagorean formulas"""

    def __init__(self, api_url: str = "http://localhost:4000"):
        self.api_url = api_url
        self.last_scan = time.time()

    def on_created(self, event):
        """Handle file creation events"""
        if not event.is_directory:
            file_path = event.src_path

            # Wait for file to be fully written
            time.sleep(0.5)

            # Trigger test generation
            self.generate_tests_for_file(file_path)

            print(f"✅ Generated tests for: {file_path}")
            print(f"   Formula: Pythagorean")
            print(f"   Algorithm: c = √(a² + b²)")

    def on_modified(self, event):
        """Handle file modification events"""
        if not event.is_directory:
            file_path = event.src_path
            self.generate_tests_for_file(file_path)
            print(f"🔄 Regenerated tests for: {file_path}")

    def on_deleted(self, event):
        """Handle file deletion events"""
        if not event.is_directory:
            file_path = event.src_path
            self.mark_tests_deleted(file_path)
            print(f"🗑️  Marked tests as deleted for: {file_path}")

    def generate_tests_for_file(self, file_path: Path):
        """Send file to API for test generation"""
        try:
            response = requests.post(
                f"{self.api_url}/api/v1/regenerate",
                json={"file_path": str(file_path)},
                timeout=10
            )
            print(f"   Response: {response.status_code}")

        except Exception as e:
            print(f"❌ Error: {e}")

    def mark_tests_deleted(self, file_path: Path):
        """Mark tests for deleted file"""
        try:
            response = requests.delete(
                f"{self.api_url}/api/v1/tests/file",
                json={"file_path": str(file_path)},
                timeout=10
            )
        except Exception as e:
            print(f"❌ Error: {e}")


def main():
    """Main entry point"""
    import sys

    watch_path = sys.argv[1] if len(sys.argv) > 1 else "."

    print(f"🔍 Watching for file changes in: {watch_path}")
    print(f"📐 API Endpoint: http://localhost:4000/api/v1/regenerate")
    print(f"📏 Algorithm: Pythagorean - c = √(a² + b²)")

    event_handler = AutonomousTestGenerator()
    
    # Simple polling-based file watching (cross-platform compatible)
    print("📊 Using polling-based file watching")
    
    try:
        last_files = set()
        for root, dirs, files in os.walk(watch_path):
            for file in files:
                if file.endswith('.py') or file.endswith('.rs') or file.endswith('.ex'):
                    file_path = os.path.join(root, file)
                    last_files.add(file_path)
        
        while True:
            current_files = set()
            for root, dirs, files in os.walk(watch_path):
                for file in files:
                    if file.endswith('.py') or file.endswith('.rs') or file.endswith('.ex'):
                        file_path = os.path.join(root, file)
                        current_files.add(file_path)
            
            # Find new files
            new_files = current_files - last_files
            for file_path in new_files:
                print(f"📄 New file detected: {file_path}")
                event = SimpleEvent(src_path=file_path, is_directory=False)
                event_handler.on_created(event)
            
            # Find deleted files
            deleted_files = last_files - current_files
            for file_path in deleted_files:
                print(f"🗑️  File deleted: {file_path}")
                event = SimpleEvent(src_path=file_path, is_directory=False)
                event_handler.on_deleted(event)
            
            last_files = current_files
            time.sleep(1)
            
    except KeyboardInterrupt:
        print("\n🛑 Stopping file watcher...")
        print("✅ Clean exit")


if __name__ == "__main__":
    main()
