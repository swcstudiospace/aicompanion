#!/usr/bin/env python3
"""
Demo Runner - Full Working Demo of Autonogrammer AutoQC + RPQE System
"""

import json
import sys
import time
import requests
from pathlib import Path


def load_code_sample(path: str) -> str:
    """Load code sample from file"""
    with open(path, "r") as f:
        return f.read()


def analyze_code(code: str) -> dict:
    """Send code to Phoenix API for analysis"""
    try:
        response = requests.post(
            "http://localhost:4000/api/v1/analyze",
            json={"code": code},
            headers={"Content-Type": "application/json"},
            timeout=10,
        )
        response.raise_for_status()
        return response.json()
    except requests.exceptions.RequestException as e:
        return {
            "error": str(e),
            "autoqc": {"overall_score": 0.0},
            "rpqe_metrics": {"coherence_score": 0.0},
        }


def display_results(result: dict, code_sample: str):
    """Display analysis results"""
    print("\n" + "=" * 70)
    print("AUTONOMER CODE QUALITY ANALYSIS")
    print("=" * 70)

    # AutoQC Results
    autoqc = result.get("autoqc", {})
    overall_score = autoqc.get("overall_score", 0.0)
    compliance = autoqc.get("compliance_rate", 0.0)

    print(f"\n📊 Overall AutoQC Score: {overall_score:.1f}/100")
    print(f"   Compliance Rate: {compliance:.1f}%")

    practices = autoqc.get("practices", {})
    if practices:
        print("\n🎯 AutoQC Practice Scores:")
        for practice_name, practice_data in practices.items():
            if isinstance(practice_data, dict):
                score = practice_data.get("score", 0.0)
                compliant = practice_data.get("compliant", False)
                status = "✅" if compliant else "❌"
                print(f"   {status} {practice_name}: {score:.1f}/100")

    # RPQE Metrics
    rpqe = result.get("rpqe_metrics", {})
    if rpqe:
        print("\n⚛️  RPQE Metrics:")
        print(f"   Coherence: {rpqe.get('coherence_score', 0.0):.3f}")
        print(f"   Superposition Branches: {rpqe.get('superposition_branches', 0)}")
        print(f"   Entanglement Latency: {rpqe.get('entanglement_latency_ms', 0.0)}ms")
        print(f"   Feedback Level: {rpqe.get('feedback_level', 0)}")

    # Recommendations
    recommendations = result.get("recommendations", [])
    if recommendations:
        print("\n💡 Recommendations:")
        for rec in recommendations[:5]:  # Show top 5
            print(f"   • {rec}")

    # Code Preview
    lines = code_sample.split("\n")
    preview_lines = lines[:5] if len(lines) > 5 else lines
    print("\n📝 Code Sample (first 5 lines):")
    for i, line in enumerate(preview_lines, 1):
        print(f"   {i}: {line}")
    if len(lines) > 5:
        print(f"   ... ({len(lines) - 5} more lines)")


def main():
    """Main demo runner"""
    print("\n🚀 AUTONOMER DEMO - AutoQC + RPQE System")
    print("   Full working demonstration of code quality analysis\n")

    # Check if API is running
    print("Checking API availability...")
    try:
        response = requests.get("http://localhost:4000/health", timeout=5)
        if response.status_code == 200:
            health = response.json()
            print(f"✅ System Status: {health.get('status', 'unknown')}")
            print(f"   Version: {health.get('version', 'unknown')}")
        else:
            print("⚠️  Warning: API not fully healthy")
    except requests.exceptions.RequestException:
        print("❌ Error: API not available")
        print("   Please start Phoenix app: cd phoenix_app && mix phx.server")
        print("   Or use Docker: docker-compose up")
        sys.exit(1)

    # Load demo code samples
    samples_dir = Path(__file__).parent / "examples" / "code_quality_demo" / "input_samples"

    if samples_dir.exists():
        print(f"\n📁 Loading code samples from: {samples_dir}")

        # Analyze each sample
        for sample_file in sorted(samples_dir.glob("*.py")):
            print(f"\n{'─' * 70}")
            print(f"Analyzing: {sample_file.name}")
            print("─" * 70)

            code = load_code_sample(str(sample_file))
            result = analyze_code(code)
            display_results(result, code)

            time.sleep(1)  # Delay for readability
    else:
        print(f"\n❌ Error: Sample directory not found: {samples_dir}")
        print("   Creating sample code...")

        # Create sample code
        sample_code = """# AutoQC-Compliant Code Example

def process_user(user_data: dict) -> dict:
    '''
    Validate user data at boundaries
    '''
    if not user_data:
        return {
            'status': 'error',
            'message': 'Invalid user data',
            'code': 400
        }
    
    # Validate required fields
    required_fields = ['name', 'email']
    for field in required_fields:
        if field not in user_data:
            return {
                'status': 'error',
                'message': f'Missing required field: {field}',
                'code': 400
            }
    
    # Validate email format
    email = user_data.get('email', '')
    if '@' not in email or '.' not in email:
        return {
            'status': 'error',
            'message': 'Invalid email format',
            'code': 400
        }
    
    # Success case
    return {
        'status': 'success',
        'message': 'User data valid',
        'code': 200,
        'data': {
            'name': user_data.get('name'),
            'email': user_data
        }
    }
"""

        # Create sample directory
        samples_dir.mkdir(parents=True, exist_ok=True)
        sample_file = samples_dir / "sample_code.py"
        sample_file.write_text(sample_code)

        print(f"✅ Created sample: {sample_file.name}")

        # Analyze the sample
        result = analyze_code(sample_code)
        display_results(result, sample_code)

    print("\n" + "=" * 70)
    print("Demo complete! View Coherence Guardian: http://localhost:4000/dashboard")
    print("=" * 70)


if __name__ == "__main__":
    main()
