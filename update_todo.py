with open('/home/greg/Documenti/analog-vibes/doit.txt', 'r') as f:
    content = f.read()
content = content.replace(
    '- [ ] `TESTER-SECTION-DIAG-01`',
    '- [x] `TESTER-SECTION-DIAG-01`'
)
with open('/home/greg/Documenti/analog-vibes/doit.txt', 'w') as f:
    f.write(content)
print('Updated')
