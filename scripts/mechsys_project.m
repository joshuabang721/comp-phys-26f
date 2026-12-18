function mechsys_project(~)

disp("Group Members: Josh Bang");

%% Video Analysis

t = jsondecode(fileread("output\mechsys_t.json"));
vx = jsondecode(fileread("output\mechsys_vx.json"));

disp("The system seems to be a second-order over-damped stable system. Since the variable being tracked is the horizontal velocity of a spot on the wheel, it's best modeled as an over-damped system with oscillatory motion.");
disp("The behavior of the system was what I expected. As the wheel rotated, its horizontal velocity would grow and shrink periodically. The overall magnitude of the velocity would decrease over time as friction caused the wheel to lose energy.");

%% Fit: 'x velocity fit'.
[xData, yData] = prepareCurveData( t, vx );

% Set up fittype and options.
ft = fittype('a*exp(-b*t)*cos(w*t+phi)', 'independent', 't', 'dependent', 'vx');
opts = fitoptions('Method', 'NonlinearLeastSquares');
opts.Display = 'Off';
opts.StartPoint = [43.4299 0.4170 2.4350 6.9644];

% Fit model to data.
fitresult = fit( xData, yData, ft, opts );

% Plot fit with data.
figure(1);
hold on;
grid on;
h = plot( fitresult, xData, yData );
title("Wheel Rim Horizontal Velocity");
xlabel("Time");
ylabel("Velocity (x Direction)");
legend(h, 'vx vs. t', 'vx fit', 'Location', 'NorthEast');
hold off;

%% Convolution: Step Function and Ramp Function

syms s t;

a = fitresult.a;
b = fitresult.b;
w = fitresult.w;
phi = fitresult.phi;

h_t = a * exp(-b * t)*cos(w * t + phi);
disp("h(t) = " + a + " * exp(-" + b + " * t) * cos(" + w + " * t + " + phi + ")");

step_t = heaviside(t - 0.0) - heaviside(t - 4.0);
ramp_t = t * (heaviside(t - 0.0) - heaviside(t - 3.0));

H_s = laplace(h_t, t, s);
STEP_s = laplace(step_t, t, s);
RAMP_s = laplace(ramp_t, t, s);

STEP_RESPONSE_s = STEP_s * H_s;
RAMP_RESPONSE_s = RAMP_s * H_s;

step_response_t = ilaplace(STEP_RESPONSE_s, s, t);
ramp_response_t = ilaplace(RAMP_RESPONSE_s, s, t);

step_response = matlabFunction(step_response_t, 'Vars', t);
ramp_response = matlabFunction(ramp_response_t, 'Vars', t);

figure(2);
hold on;
grid on;
fplot(step_response, [0 8])
title("Response to Step Input");
xlabel("Time");
ylabel("Velocity (x Direction)");
hold off;

figure(3);
hold on;
grid on;
fplot(ramp_response, [0 8])
title("Response to Ramp Input");
xlabel("Time");
ylabel("Velocity (x Direction)");
hold off;

end