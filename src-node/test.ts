import { Buffer } from 'buffer';
import isValidUTF8 from 'utf-8-validate';

console.log('✅ Module imported successfully!');

// Create a buffer with valid UTF-8 text
const validBuffer = Buffer.from('Hello, world! 👋');

// Create a buffer with an invalid UTF-8 sequence
const invalidBuffer = Buffer.from([0xff, 0xfe, 0xfd]);

// Run the tests
export const isTest1Valid = isValidUTF8(validBuffer);
export const isTest2Valid = isValidUTF8(invalidBuffer);

console.log(`Is "Hello, world! 👋" valid UTF-8? --> ${isTest1Valid}`);
console.log('Is an invalid sequence valid UTF-8? -->', isTest2Valid);

// Final check
if (isTest1Valid && !isTest2Valid) {
  console.log('\n🎉 Success! The native addon works correctly.');
} else {
  console.log('\n🤔 Something went wrong. The results are incorrect.');
}
