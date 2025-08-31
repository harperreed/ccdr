This is the python version:

```python

#!/usr/bin/env python3
"""
ABOUTME: Contact corruption detection script for identifying comingled and duplicate VCF contacts
ABOUTME: Analyzes VCF files to find email cross-contamination, name/email mismatches, and duplicates
"""

import os
import re
import sys
from collections import defaultdict
from pathlib import Path

class ContactCorruptionDetector:
    def __init__(self, vcf_directory):
        self.vcf_directory = Path(vcf_directory)
        self.contacts = {}
        self.email_to_contacts = defaultdict(list)
        self.name_to_contacts = defaultdict(list)
        self.issues = []

    def parse_vcf_file(self, vcf_path):
        """Parse a VCF file and extract key contact information"""
        contact_info = {
            'file': vcf_path.name,
            'path': str(vcf_path),
            'full_name': None,
            'first_name': None,
            'last_name': None,
            'emails': [],
            'uid': None,
            'organization': None
        }
        
        try:
            with open(vcf_path, 'r', encoding='utf-8') as f:
                content = f.read()
                
            # Extract full name (FN)
            fn_match = re.search(r'^FN:(.+)$', content, re.MULTILINE)
            if fn_match:
                contact_info['full_name'] = fn_match.group(1).strip()
            
            # Extract structured name (N)
            n_match = re.search(r'^N:([^;]*);([^;]*)', content, re.MULTILINE)
            if n_match:
                contact_info['last_name'] = n_match.group(1).strip()
                contact_info['first_name'] = n_match.group(2).strip()
            
            # Extract all emails
            email_matches = re.findall(r'EMAIL[^:]*:([^@\s]+@[^@\s]+\.[^@\s]+)', content, re.IGNORECASE)
            contact_info['emails'] = [email.strip() for email in email_matches]
            
            # Extract UID
            uid_match = re.search(r'^UID:(.+)$', content, re.MULTILINE)
            if uid_match:
                contact_info['uid'] = uid_match.group(1).strip()
            
            # Extract organization
            org_match = re.search(r'^ORG:(.+)$', content, re.MULTILINE)
            if org_match:
                contact_info['organization'] = org_match.group(1).strip()
                
        except Exception as e:
            print(f"Error parsing {vcf_path}: {e}")
            
        return contact_info

    def load_all_contacts(self):
        """Load and parse all VCF files in the directory"""
        vcf_files = list(self.vcf_directory.glob("*.vcf"))
        print(f"Loading {len(vcf_files)} VCF files...")
        
        for vcf_file in vcf_files:
            contact = self.parse_vcf_file(vcf_file)
            self.contacts[vcf_file.name] = contact
            
            # Index by email
            for email in contact['emails']:
                self.email_to_contacts[email.lower()].append(contact)
            
            # Index by name
            if contact['full_name']:
                self.name_to_contacts[contact['full_name'].lower()].append(contact)

    def detect_email_cross_contamination(self):
        """Find contacts with emails that belong to different people"""
        print("\n🔍 Detecting email cross-contamination...")
        
        for email, contacts in self.email_to_contacts.items():
            if len(contacts) > 1:
                # Same email in multiple contacts
                names = set()
                for contact in contacts:
                    if contact['full_name']:
                        names.add(contact['full_name'].lower())
                
                if len(names) > 1:
                    self.issues.append({
                        'type': 'email_cross_contamination',
                        'severity': 'HIGH',
                        'email': email,
                        'affected_contacts': [(c['file'], c['full_name']) for c in contacts],
                        'description': f"Email {email} appears in contacts with different names: {', '.join(names)}"
                    })

    def detect_name_email_mismatches(self):
        """Find contacts where name and email suggest different people"""
        print("🔍 Detecting name/email mismatches...")
        
        suspicious_patterns = [
            # Common mismatches we've seen
            (r'.*mendler.*', r'.*engates.*'),
            (r'.*engates.*', r'.*mendler.*'),
            (r'.*wilson.*', r'.*tek.*'),
            (r'.*tek.*', r'.*wilson.*'),
            (r'.*dennis.*', r'.*mendoza.*'),
            (r'.*mendoza.*', r'.*dennis.*'),
        ]
        
        for filename, contact in self.contacts.items():
            if not contact['full_name'] or not contact['emails']:
                continue
                
            name_lower = contact['full_name'].lower()
            
            for email in contact['emails']:
                email_lower = email.lower()
                
                for name_pattern, email_pattern in suspicious_patterns:
                    if re.search(name_pattern, name_lower) and re.search(email_pattern, email_lower):
                        self.issues.append({
                            'type': 'name_email_mismatch',
                            'severity': 'HIGH',
                            'file': filename,
                            'name': contact['full_name'],
                            'email': email,
                            'description': f"Suspicious: contact '{contact['full_name']}' has email '{email}' - possible comingling"
                        })

    def detect_duplicate_contacts(self):
        """Find likely duplicate contacts"""
        print("🔍 Detecting duplicate contacts...")
        
        for name, contacts in self.name_to_contacts.items():
            if len(contacts) > 1:
                # Multiple contacts with same name
                files = [c['file'] for c in contacts]
                emails = set()
                for contact in contacts:
                    emails.update(contact['emails'])
                
                self.issues.append({
                    'type': 'duplicate_contacts',
                    'severity': 'MEDIUM',
                    'name': contacts[0]['full_name'],
                    'files': files,
                    'unique_emails': len(emails),
                    'total_emails': sum(len(c['emails']) for c in contacts),
                    'description': f"Found {len(contacts)} contacts named '{contacts[0]['full_name']}'"
                })

    def detect_malformed_uids(self):
        """Find UIDs that might cause sync issues"""
        print("🔍 Detecting malformed UIDs...")
        
        for filename, contact in self.contacts.items():
            if contact['uid']:
                uid = contact['uid']
                # Check for problematic UID patterns
                if '_' in uid or ' ' in uid or not re.match(r'^[a-zA-Z0-9\-]+$', uid):
                    self.issues.append({
                        'type': 'malformed_uid',
                        'severity': 'MEDIUM',
                        'file': filename,
                        'uid': uid,
                        'description': f"UID '{uid}' contains problematic characters (underscores, spaces, etc.)"
                    })

    def detect_photo_issues(self):
        """Find contacts with potentially problematic PHOTO properties"""
        print("🔍 Detecting photo issues...")
        
        for filename, contact in self.contacts.items():
            vcf_path = Path(contact['path'])
            try:
                with open(vcf_path, 'r', encoding='utf-8') as f:
                    content = f.read()
                
                if 'PHOTO;ENCODING=B:' in content:
                    # Check for non-standard photo properties
                    if 'X-SHARED-PHOTO-DISPLAY-PREF' in content:
                        self.issues.append({
                            'type': 'photo_property_issue',
                            'severity': 'MEDIUM',
                            'file': filename,
                            'description': "Contains X-SHARED-PHOTO-DISPLAY-PREF property that may cause sync issues"
                        })
            except Exception as e:
                pass  # Skip files we can't read

    def generate_report(self):
        """Generate a comprehensive corruption report"""
        print("\n" + "="*70)
        print("📊 CONTACT CORRUPTION DETECTION REPORT")
        print("="*70)
        
        if not self.issues:
            print("✅ No corruption issues detected!")
            return
        
        # Group issues by severity
        high_issues = [i for i in self.issues if i['severity'] == 'HIGH']
        medium_issues = [i for i in self.issues if i['severity'] == 'MEDIUM']
        
        print(f"\n🚨 HIGH PRIORITY ISSUES: {len(high_issues)}")
        print("-" * 40)
        for issue in high_issues:
            print(f"• {issue['type'].upper()}: {issue['description']}")
            if 'file' in issue:
                print(f"  File: {issue['file']}")
            if 'affected_contacts' in issue:
                print(f"  Affected: {', '.join([f'{name} ({file})' for file, name in issue['affected_contacts']])}")
            print()
        
        print(f"\n⚠️  MEDIUM PRIORITY ISSUES: {len(medium_issues)}")
        print("-" * 40)
        for issue in medium_issues:
            print(f"• {issue['type'].upper()}: {issue['description']}")
            if 'file' in issue:
                print(f"  File: {issue['file']}")
            print()
        
        print("\n💡 RECOMMENDATIONS:")
        print("-" * 40)
        if high_issues:
            print("1. Fix HIGH priority issues immediately - these indicate data corruption")
            print("2. Review email cross-contamination cases manually")
            print("3. Merge or separate duplicate contacts as appropriate")
        if medium_issues:
            print("4. Fix malformed UIDs to prevent sync issues")
            print("5. Remove problematic PHOTO properties if sync fails")

    def run_full_analysis(self):
        """Run complete contact corruption analysis"""
        print("🏥 Starting Contact Corruption Detection...")
        
        self.load_all_contacts()
        
        self.detect_email_cross_contamination()
        self.detect_name_email_mismatches()
        self.detect_duplicate_contacts()
        self.detect_malformed_uids()
        self.detect_photo_issues()
        
        self.generate_report()


def main():
    if len(sys.argv) > 1:
        vcf_directory = sys.argv[1]
    else:
        vcf_directory = "."
    
    if not os.path.exists(vcf_directory):
        print(f"Error: Directory '{vcf_directory}' not found")
        sys.exit(1)
    
    detector = ContactCorruptionDetector(vcf_directory)
    detector.run_full_analysis()


if __name__ == "__main__":
    main()

```

