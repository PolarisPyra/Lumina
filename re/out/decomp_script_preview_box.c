=== FUN_1400b7ca0 1400b7ca0

/* WARNING: Function: __security_check_cookie replaced with injection: security_check_cookie */

void FUN_1400b7ca0(undefined8 *param_1,undefined8 *param_2,longlong param_3,float *param_4,
                  float param_5)

{
  float fVar1;
  float fVar2;
  undefined4 uVar3;
  int iVar4;
  float fVar5;
  float fVar6;
  undefined1 auStack_e8 [32];
  float local_c8;
  undefined4 local_c0;
  undefined4 local_b8;
  undefined8 local_a8;
  undefined8 local_a0;
  ulonglong local_98;
  
  local_98 = DAT_1403f19c0 ^ (ulonglong)auStack_e8;
  local_a0 = 0;
  local_a8 = 0;
  iVar4 = GdipCreatePath(0,&local_a8);
  uVar3 = DAT_1403987c4;
  fVar1 = *param_4;
  fVar6 = param_4[1];
  fVar5 = param_4[2];
  fVar2 = param_4[3];
  local_b8 = DAT_1403987c4;
  local_c0 = DAT_1403987d8;
  local_c8 = param_5;
  local_a0._0_4_ = iVar4;
  iVar4 = GdipAddPathArc(local_a8,fVar1,fVar6,param_5);
  fVar5 = (fVar1 + fVar5) - param_5;
  local_b8 = uVar3;
  if (iVar4 != 0) {
    local_a0._0_4_ = iVar4;
  }
  local_c0 = DAT_1403987e8;
  local_c8 = param_5;
  iVar4 = GdipAddPathArc(local_a8,fVar5,fVar6,param_5);
  fVar6 = (fVar6 + fVar2) - param_5;
  local_b8 = uVar3;
  if (iVar4 != 0) {
    local_a0._0_4_ = iVar4;
  }
  local_c0 = DAT_1403987f0;
  local_c8 = param_5;
  iVar4 = GdipAddPathArc(local_a8,fVar5,fVar6,param_5);
  local_b8 = uVar3;
  if (iVar4 != 0) {
    local_a0._0_4_ = iVar4;
  }
  local_c0 = DAT_1403987f4;
  local_c8 = param_5;
  iVar4 = GdipAddPathArc(local_a8,fVar1,fVar6,param_5);
  if (iVar4 != 0) {
    local_a0._0_4_ = iVar4;
  }
  iVar4 = GdipClosePathFigures(local_a8);
  if (iVar4 != 0) {
    local_a0._0_4_ = iVar4;
  }
  if (param_3 != 0) {
    iVar4 = GdipFillPath(*param_1,*(undefined8 *)(param_3 + 8),local_a8);
    if (iVar4 != 0) {
      *(int *)(param_1 + 1) = iVar4;
    }
  }
  if (param_2 != (undefined8 *)0x0) {
    iVar4 = GdipDrawPath(*param_1,*param_2,local_a8);
    if (iVar4 != 0) {
      *(int *)(param_1 + 1) = iVar4;
    }
  }
  GdipDeletePath(local_a8);
  return;
}


