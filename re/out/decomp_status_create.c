=== FUN_1400e8410 1400e8410

/* WARNING: Function: __security_check_cookie replaced with injection: security_check_cookie */
/* WARNING: Globals starting with '_' overlap smaller symbols at the same address */

undefined8 FUN_1400e8410(longlong param_1)

{
  int *piVar1;
  longlong *plVar2;
  longlong lVar3;
  code *pcVar4;
  char cVar5;
  int iVar6;
  uint uVar7;
  undefined8 uVar8;
  undefined1 auStack_68 [32];
  undefined4 local_48;
  undefined4 local_40;
  undefined4 local_38;
  undefined4 uStack_34;
  undefined4 local_30;
  undefined4 local_2c;
  undefined4 local_28;
  undefined4 local_24;
  ulonglong local_20;
  
  local_20 = DAT_1403f19c0 ^ (ulonglong)auStack_68;
  iVar6 = OnCreate();
  if (iVar6 != -1) {
    if (param_1 == 0) {
      local_38 = 1;
      FUN_14012f138(0,0x14,&local_38,4);
      local_38 = 0x1f1f1f;
      FUN_14012f138(0,0x23,&local_38,4);
      uVar8 = 0;
    }
    else {
      iVar6 = GetDpiForWindow(*(undefined8 *)(param_1 + 0x40));
      DAT_1403f26d4 = (iVar6 + 0x5fU) / 0x60;
      local_38 = 1;
      FUN_14012f138(*(undefined8 *)(param_1 + 0x40),0x14,&local_38,4);
      local_38 = 0x1f1f1f;
      FUN_14012f138(*(undefined8 *)(param_1 + 0x40),0x23,&local_38,4);
      uVar8 = *(undefined8 *)(param_1 + 0x40);
    }
    uVar7 = GetDpiForWindow(uVar8);
    *(float *)(param_1 + 0x9ec8) = (float)((double)uVar7 / _DAT_140398700);
    if (DAT_1404066e8 == 0) {
      *(undefined4 *)(param_1 + 0x5dc) = 1;
    }
    plVar2 = (longlong *)(param_1 + 0x6f0);
    iVar6 = (**(code **)(*plVar2 + 0x640))(plVar2,param_1,0x50402808,0xe806);
    if (iVar6 != 0) {
      pcVar4 = *(code **)(*plVar2 + 0x3c8);
      uVar7 = (**(code **)(*plVar2 + 0x380))(plVar2);
      (*pcVar4)(plVar2,uVar7 | 0x34);
      DAT_1403f0970 = 0;
      DAT_140404438 = 1;
      local_40 = 0;
      local_48 = 0;
      FUN_140107e74(0x146,0x146,0,0);
      local_40 = 0;
      local_48 = 0;
      FUN_140107e74(0x80,0x80,0,0);
      local_40 = 0;
      local_48 = 0;
      FUN_140107e74(0x7f,0x7f,0,0);
      local_40 = 0;
      local_48 = 0;
      FUN_140107e74(0x138,0x138,0,0);
      cVar5 = FUN_1400e8ad0(param_1);
      if (cVar5 != '\0') {
        lVar3 = param_1 + 0x67f0;
        iVar6 = FUN_140174668(lVar3,param_1,0x50008200,0xe801);
        if (iVar6 != 0) {
          local_30 = 0;
          local_2c = 0x155;
          local_28 = 0x81;
          local_24 = 0x14a;
          FUN_140175b9c(lVar3,&local_30,4);
          FUN_140176218(lVar3,0,(int)(*(float *)(param_1 + 0x9ec8) * _DAT_1403987dc));
          FUN_140176218(lVar3,1,(int)(*(float *)(param_1 + 0x9ec8) * DAT_1403987c4));
          FUN_140176218(lVar3,2,(int)(*(float *)(param_1 + 0x9ec8) * DAT_1403987c4));
          FUN_140176218(lVar3,3,(int)(*(float *)(param_1 + 0x9ec8) * _DAT_1403987c0));
          iVar6 = (int)(*(float *)(param_1 + 0x9ec8) + *(float *)(param_1 + 0x9ec8));
          *(int *)(param_1 + 0x69c0) = iVar6;
          *(int *)(param_1 + 0x69c4) = iVar6;
          cVar5 = FUN_1400e9370(param_1);
          if (cVar5 != '\0') {
            FUN_1401861cc(param_1 + 0x1f0,0,0xe828,0xe83b);
            (**(code **)(*plVar2 + 0x3d8))(plVar2,0xf000);
            FUN_14016f840(param_1,0xf000);
            FUN_14016f81c(param_1,plVar2,0,0);
            FUN_14016f81c(param_1,param_1 + 0x2e00,0,0);
            FUN_14016f828(param_1,param_1 + 0x1ab0,param_1 + 0x2e00);
            FUN_14016f81c(param_1,param_1 + 0x54a0,0,0);
            FUN_14016f828(param_1,param_1 + 0x4150,param_1 + 0x54a0);
            FUN_14016f81c(param_1,param_1 + 0x6d90,0,0);
            FUN_14016f81c(param_1,param_1 + 0x7450,0,0);
            FUN_14016f81c(param_1,param_1 + 0x7d20,0,0);
            FUN_14016f81c(param_1,param_1 + 0x8550,0,0);
            FUN_140185194(0x80,0);
            uVar8 = FUN_14016f834(param_1,0xf000);
            uVar8 = FUN_1400c0ae0(uVar8,&local_38,0x7d);
            local_48 = 0;
            FUN_140180c84(param_1 + 0x380,1,0x7e,uVar8);
            *(undefined4 *)(param_1 + 0x20c) = 0xe800;
            *(undefined4 *)(param_1 + 0x22c) = 0;
            LOCK();
            piVar1 = (int *)(CONCAT44(uStack_34,local_38) + -8);
            iVar6 = *piVar1;
            *piVar1 = *piVar1 + -1;
            UNLOCK();
            if (iVar6 < 2) {
              (**(code **)(**(longlong **)(CONCAT44(uStack_34,local_38) + -0x18) + 8))();
            }
            DAT_1404024e0 = 1;
            return 0;
          }
        }
      }
    }
  }
  return 0xffffffff;
}


