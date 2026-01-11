document.getElementById('checkBtn').addEventListener('click', checkStrength);
document.getElementById('passwordInput').addEventListener('keypress', function (e) {
    if (e.key === 'Enter') {
        checkStrength();
    }
});

async function checkStrength() {
    const password = document.getElementById('passwordInput').value;
    const resultDiv = document.getElementById('result');

    if (!password) {
        resultDiv.textContent = '';
        resultDiv.className = 'result';
        return;
    }

    try {
        const response = await fetch('/api/check', {
            method: 'POST',
            headers: {
                'Content-Type': 'application/json',
            },
            body: JSON.stringify({ password: password }),
        });

        if (!response.ok) {
            throw new Error('Network response was not ok');
        }

        const data = await response.json();

        // Update UI
        resultDiv.textContent = `Strength: ${data.strength} (Score: ${data.score}/5)`;
        resultDiv.className = `result ${data.strength}`;

    } catch (error) {
        console.error('Error:', error);
        resultDiv.textContent = 'Error checking strength';
        resultDiv.className = 'result';
    }
}
