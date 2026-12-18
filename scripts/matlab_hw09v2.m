%%  Homework 09

%   GitHub: https://github.com/joshuabang721/comp-phys-26f

function matlab_hw09v2(pathstr)

paths = string(jsondecode(fileread(pathstr)));

initial_loss_true = jsondecode(fileread(paths(1)));
initial_loss_sim = jsondecode(fileread(paths(2)));
dLdw1_true = jsondecode(fileread(paths(3)));
dLdw1_sim = jsondecode(fileread(paths(4)));

disp("Initial Loss:");
disp("Analytic value = " + initial_loss_true);
disp("Simulated value = " + initial_loss_sim);
disp("Error = " + (initial_loss_sim - initial_loss_true)/initial_loss_true);

%%  Problem 1. Verify ∂L/∂w1 by finite differences

h = [0.01, 0.0001, 0.000001, 0.00000001];
figure(1);
hold on;
grid on;
plot(log10(h), dLdw1_sim);
yline(dLdw1_true);
title("∂L/∂w1 Approximation");
xlabel("Step Size (log(h))");
ylabel("∂L/∂w1");
legend("Simulated Value", "Analytic Value", Location="southwest");
hold off;

disp("The error does not decrease indefinitely because the decrease in error from a smaller h value (O(h)) is mitigated by the computer's finite precision (O(1/h)).");

%%  Problem 2. Full-batch gradient descent for the 1–2–1 MLP

initial_loss_gradient = jsondecode(fileread(paths(5)));
final_parameters = jsondecode(fileread(paths(6)));
loss_k = jsondecode(fileread(paths(7)));

Loss = initial_loss_gradient(1);
dLdw1 = initial_loss_gradient(2);
dLdb1 = initial_loss_gradient(3);
dLdv1 = initial_loss_gradient(4);
dLdw2 = initial_loss_gradient(5);
dLdb2 = initial_loss_gradient(6);
dLdv2 = initial_loss_gradient(7);
dLdc = initial_loss_gradient(8);

disp("Initial loss = " + Loss);
disp("Initial dLdw1 = " + dLdw1);
disp("Initial dLdb1 = " + dLdb1);
disp("Initial dLdv1 = " + dLdv1);
disp("Initial dLdw2 = " + dLdw2);
disp("Initial dLdb2 = " + dLdb2);
disp("Initial dLdv2 = " + dLdv2);
disp("Initial dLdc = " + dLdc);
disp(newline);

w1 = final_parameters(1);
b1 = final_parameters(2);
v1 = final_parameters(3);
w2 = final_parameters(4);
b2 = final_parameters(5);
v2 = final_parameters(6);
c = final_parameters(7);
f = @(x) v1*tanh(w1*x+b1) + v2*tanh(w2*x+b2) + c;


disp("w1 = " + w1);
disp("b1 = " + b1);
disp("v1 = " + v1);
disp("w2 = " + w2);
disp("b2 = " + b2);
disp("v2 = " + v2);
disp("c = " + c);
disp(newline);

x = [ -2.0, -1.5, -1.0, -0.5, 0.0, 0.5, 1.0, 1.5, 2.0 ];
y = [ 0.018316, 0.105399, 0.367879, 0.778801, 1.000000, 0.778801, 0.367879, 0.105399, 0.018316 ];

figure(2);
hold on;
grid on;
fplot(f, [-2 2]);
plot(x, y, "o");
title("Fitted Network");
xlabel("Input (x)");
ylabel("Output (y(x))");
legend("Fitted", "Data")
hold off;

disp("As evident by the graph, the trained network fits the data extremely closely. There is some deviation, for example at x = 0.0 and at x = -1.5, but overall the fitted curve matches the original gaussian distribution quite well.");
disp(newline);

idx = [1, 51, 101, 201, 501];
figure(3);
hold on;
grid on;
plot(log(loss_k));
plot(idx, log(loss_k([idx])), "o");
title("Loss Minimization");
xlabel("Iteration (k)");
ylabel("Loss (log(L))");
hold off;

disp("Loss(0) = " + loss_k(1));
disp("Loss(50) = " + loss_k(51));
disp("Loss(100) = " + loss_k(101));
disp("Loss(200) = " + loss_k(201));
disp("Loss(500) = " + loss_k(501));

end